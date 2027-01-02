//! Battle geometry measurements and one common, ratio-preserving scene layout.
//! Species dimensions come from the loaded pack; numbers here describe our art.
use bevy::prelude::*;

/// A single scene unit conversion, never a per-participant readability clamp.
pub(crate) const WORLD_UNITS_PER_METER: f32 = 2.65;

/// Match the pack's listed physical dimension to an authored body reference.
/// Most standing bodies use Y. Explicit exceptions exclude scenery/effects or
/// follow authored body length. These are original-art measurements, not a
/// duplicate catalogue of Pokédex dimensions.
pub(crate) fn reference_span(species: &str, min: Vec3, max: Vec3) -> f32 {
    let extent = max - min;
    let height_ratio = match species {
        // Ground to fitted dorsal coat; flames are included only in fit bounds.
        "CYNDAQUIL" => 0.716_729 / 1.25,
        // Standing horn span; raised tail tufts remain in fit/culling bounds.
        "TAUROS" => 1.1175279 / 1.28,
        // Capsule only; disturbed soil is not part of the animal's height.
        "DIGLETT" => 0.8126839 / 0.82,
        // Tail-to-face centerline of the current authored pose, excluding horns.
        "ONIX" => 2.867_740_6 / 1.72,
        "GYARADOS" => 2.7092259 / 1.40,
        "EKANS" => 2.485_483_5 / 1.18,
        "ARBOK" => 2.329_859_6 / 1.18,
        "DRATINI" | "DRAGONAIR" => 2.241_65 / 1.18,
        "STEELIX" => 2.867_623_2 / 1.45,
        // Longitudinal nose-to-tail extent, not fin/lure height.
        "MAGIKARP" | "GOLDEEN" | "SEAKING" | "REMORAID" | "CHINCHOU" | "LANTURN" | "MANTINE"
        | "DUNSPARCE" | "CATERPIE" | "WEEDLE" | "YANMA"
        // The Northstar fish sculpts are longitudinal, not upright. Their
        // native listed inch dimensions are fish lengths (e.g. 82 inch
        // Musketunge); a tall lure or dorsal fin must not become that length.
        // Keep flight, land mammals, turtles and humanoid water species on
        // their own authored axis instead of inferring it from Water typing.
        | "JIGLET" | "TROLLURE" | "CRAPPELLER" | "LUTEBRISK" | "CINDERFIN" | "BRINEBRAZE"
        | "SCUTLET" | "BARBELISK" | "PINGLET" | "PADDARRAY" | "RILLBOW" | "TORROUT"
        | "KEYPOUT" | "LATCHUSK" | "PIKELING" | "PIKEMAN" | "MUSKETUNGE" => {
            return extent.z;
        }
        _ => 1.0,
    };
    extent.y * height_ratio
}

/// A world repose changes the measured axis, not the pack's physical size.
pub(crate) fn world_reference_span(species: &str, rig: &crate::species_rig::SpeciesRig) -> f32 {
    if rig.species == crate::species_rig::Species::Furret {
        rig.neutral_bounds.1.z - rig.neutral_bounds.0.z
    } else {
        reference_span(species, rig.neutral_bounds.0, rig.neutral_bounds.1)
    }
}

pub(crate) fn model_scale(
    species: &str,
    pokedex_size_m: Option<f32>,
    min: Vec3,
    max: Vec3,
) -> Option<f32> {
    let meters = pokedex_size_m.filter(|v| v.is_finite() && *v > 0.0)?;
    let span = reference_span(species, min, max);
    (span.is_finite() && span > 0.0).then_some(WORLD_UNITS_PER_METER * meters / span)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn body_measurements_preserve_real_relative_sizes_and_uniform_proportions() {
        let c = model_scale(
            "CYNDAQUIL",
            Some(0.508),
            Vec3::ZERO,
            Vec3::new(0.65451, 1.25, 1.073912),
        )
        .unwrap();
        let s = model_scale(
            "SUDOWOODO",
            Some(1.1938),
            Vec3::ZERO,
            Vec3::new(0.770198, 0.82, 0.226966),
        )
        .unwrap();
        assert!((s * 0.82 / (c * 0.716729) - 2.35).abs() < 1e-5);
        assert!(c * 1.25 > c * 0.716729, "flames remain above measured body");
        let original = Vec3::new(0.65451, 1.25, 1.073912);
        let scaled = original * c;
        assert!((scaled.x / scaled.y - original.x / original.y).abs() < 1e-6);
    }
    #[test]
    fn serpent_dimension_measures_body_length_not_standing_height() {
        let scale = model_scale(
            "STEELIX",
            Some(9.1948),
            Vec3::new(-0.7005319, 0.0, -0.61516),
            Vec3::new(0.7497097, 1.45, 0.4157339),
        )
        .unwrap();
        assert!((scale * 2.8676232 / WORLD_UNITS_PER_METER - 9.1948).abs() < 1e-5);
        assert!(scale * 1.45 / WORLD_UNITS_PER_METER < 5.0);
    }
    #[test]
    fn gyarados_measures_the_current_authored_centerline() {
        let mesh = crate::battle_species_models::mesh("GYARADOS").unwrap();
        let min = mesh
            .positions
            .iter()
            .map(|p| Vec3::from_array(*p))
            .fold(Vec3::splat(f32::INFINITY), Vec3::min);
        let max = mesh
            .positions
            .iter()
            .map(|p| Vec3::from_array(*p))
            .fold(Vec3::splat(f32::NEG_INFINITY), Vec3::max);
        let span = reference_span("GYARADOS", min, max);
        assert!((span - 2.7092259).abs() < 0.00001);
        assert!(span > (max - min).y * 1.8);
        let supplied_length = 7.3;
        let scale = model_scale("GYARADOS", Some(supplied_length), min, max).unwrap();
        assert!((span * scale / WORLD_UNITS_PER_METER - supplied_length).abs() < 0.00001);
    }

    #[test]
    fn missing_or_invalid_pack_dimension_never_invents_a_species_size() {
        for value in [
            None,
            Some(0.0),
            Some(-1.0),
            Some(f32::NAN),
            Some(f32::INFINITY),
        ] {
            assert!(model_scale("CYNDAQUIL", value, Vec3::ZERO, Vec3::ONE).is_none());
        }
    }
}

pub(crate) const CAMERA_FOV: f32 = 0.58;
pub(crate) const SOURCE_PIXEL_WORLD: f32 = 0.045;
const DEFAULT_SEPARATION: f32 = 5.161_395;
const FLOOR_Y: f32 = 0.12;

/// The authored Kettlurk mask, eyes and current travel point diagonally
/// (-X,+Z) in its immutable compact rig. Other battle models retain their
/// established +Z convention. Correct the outer battle pose, not mesh or rig,
/// so the articulated currents, eye tracks and weighted spray stay together.
pub(crate) fn authored_forward_yaw(model_id: &str) -> f32 {
    if model_id.eq_ignore_ascii_case("KETTLURK") {
        (-0.852_f32).atan2(0.524)
    } else {
        0.0
    }
}

/// Compute root yaw from a world heading and the actual model-local front.
pub(crate) fn battle_heading_yaw(world_heading: f32, local_front: f32) -> f32 {
    world_heading - local_front
}

/// The complete visual envelope is independent of its measurement reference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BattleBody {
    pub min: Vec3,
    pub max: Vec3,
    /// Full animation envelope; neutral bounds still define grounding and size.
    pub visual_bounds: Option<(Vec3, Vec3)>,
    /// Picture-bank sight coverage, separate from neutral size/contact and rig motion.
    pub source_bank_bounds: Option<(Vec3, Vec3)>,
    /// Native rig bound before the source-picture overlay is added.
    pub native_motion_bounds: Option<(Vec3, Vec3)>,
    pub scale: Vec3,
    /// Battle-only readability multiplier. World/pack/art dimensions stay
    /// canonical; a genuinely tiny combatant can have a larger stage model.
    pub presentation_boost: f32,
    pub reference_height: f32,
    /// Neutral model-space contact datum. Ground bodies use min.y; an authored
    /// stationary water stance can put its waterline at the sampled surface.
    pub support_y: f32,
    /// Model-local front; independent of battle identity and physical size.
    pub authored_forward_yaw: f32,
    pub modeled: bool,
    /// An authored letter plane needs an oblique establishing pose to remain legible.
    pub glyph_plane: bool,
    /// Native Northstar creatures use literal opponent-facing body poses.
    pub regional: bool,
    /// An actual human stand-in before the first party selection.
    pub human: bool,
}
impl BattleBody {
    pub(crate) fn modeled(species: &str, min: Vec3, max: Vec3, scale: f32) -> Self {
        let height = (max - min).y;
        let reference_height = match species {
            "CYNDAQUIL" => height * (0.716_729 / 1.25),
            "DIGLETT" => height * (0.8126839 / 0.82),
            _ => height,
        };
        Self {
            min,
            max,
            visual_bounds: None,
            source_bank_bounds: None,
            native_motion_bounds: None,
            scale: Vec3::splat(scale),
            presentation_boost: 1.,
            reference_height,
            support_y: min.y,
            authored_forward_yaw: authored_forward_yaw(species),
            modeled: true,
            glyph_plane: species.eq_ignore_ascii_case("UNOWN"),
            regional: crate::regional_species::is_regional_species(species),
            human: species == "TRAINER",
        }
    }
    pub(crate) fn yaw_towards(self, world_heading: f32) -> f32 {
        battle_heading_yaw(world_heading, self.authored_forward_yaw)
    }

    #[cfg(test)]
    pub(crate) fn authored_forward(self) -> Vec3 {
        let (x,z) = self.authored_forward_yaw.sin_cos();
        Vec3::new(x,0.,z)
    }

    pub(crate) fn source_card(aspect: f32) -> Self {
        Self {
            min: Vec3::new(-0.95, -0.95, -0.001),
            max: Vec3::new(0.95, 0.95, 0.001),
            visual_bounds: None,
            source_bank_bounds: None,
            native_motion_bounds: None,
            scale: Vec3::new(aspect, 1.0, 1.0),
            presentation_boost: 1.,
            reference_height: 1.9,
            support_y: -0.95,
            authored_forward_yaw: 0.,
            modeled: false,
            glyph_plane: false,
            regional: false,
            human: false,
        }
    }
    /// Reserve the existing upright source-picture bank as well as the complete
    /// sculpture/rig. Only fit bounds grow: size, feet and reference stay authored.
    pub(crate) fn with_source_card_envelope(mut self, aspect: f32) -> Self {
        let card = Self::source_card(aspect);
        let radius = card.max.x * card.scale.x;
        let min = Vec3::new(
            -radius / self.scale.x,
            self.support_y,
            -radius / self.scale.z,
        );
        let max = Vec3::new(
            radius / self.scale.x,
            self.support_y + (card.max.y - card.min.y) / self.scale.y,
            radius / self.scale.z,
        );
        let (previous_min, previous_max) = self.visual_bounds.unwrap_or((self.min, self.max));
        if self.source_bank_bounds.is_none() {
            self.native_motion_bounds = Some((previous_min, previous_max));
        }
        self.visual_bounds = Some((previous_min.min(min), previous_max.max(max)));
        self.source_bank_bounds = Some(
            self.source_bank_bounds
                .map_or((min, max), |(previous_min, previous_max)| {
                    (previous_min.min(min), previous_max.max(max))
                }),
        );
        self
    }
    pub(crate) fn sight_corners(mut self, pose: Transform) -> [Vec3; 8] {
        self.visual_bounds = self
            .source_bank_bounds
            .map(|(min, max)| (min.min(self.min), max.max(self.max)));
        self.corners(pose)
    }
    pub(crate) fn corners(self, pose: Transform) -> [Vec3; 8] {
        let (min, max) = self.visual_bounds.unwrap_or((self.min, self.max));
        std::array::from_fn(|i| {
            pose.transform_point(Vec3::new(
                if i & 1 == 0 { min.x } else { max.x },
                if i & 2 == 0 { min.y } else { max.y },
                if i & 4 == 0 { min.z } else { max.z },
            ))
        })
    }
}

/// A battle is a staged, readable duel rather than a literal field-scale
/// distance measurement. Compress severe size disparities continuously,
/// preserving the giant's exact scale and every species' own proportions.
/// Only native freestanding singles call this; retained terrain, source
/// cards, trainers, doubles, world models and Pokédex dimensions are untouched.
pub(crate) fn readable_native_stage_pair(
    mut bodies: [Option<BattleBody>; 2],
) -> [Option<BattleBody>; 2] {
    let [Some(a), Some(b)] = bodies else {
        return bodies;
    };
    if [a, b]
        .iter()
        .any(|b| !b.modeled || !b.regional || b.human || b.presentation_boost != 1.)
    {
        return bodies;
    }
    let physical = |b: BattleBody| ((b.max - b.min) * b.scale).max_element();
    let sizes = [physical(a), physical(b)];
    let small = usize::from(sizes[1] < sizes[0]);
    let large = 1 - small;
    if !sizes[small].is_finite() || !sizes[large].is_finite() || sizes[small] <= 0. {
        return bodies;
    }
    let ratio = sizes[large] / sizes[small];
    if ratio <= 2.75 {
        return bodies;
    }
    // The four-inch Midgebit beside an 84-inch guardian used to hit the
    // absolute 3.5x ceiling and occupy barely 25 pixels at the native 576px
    // viewport. Increase the cap continuously only for severe disparities
    // over 11:1. Preserve the dominant giant silhouette, independent world
    // dimensions, source bank, uniform model proportions and contact datum.
    let display_ratio = 2.75 + 0.14 * (ratio / 2.75).ln();
    let extreme_t = ((ratio - 11.0) / 9.0).clamp(0., 1.);
    let cap = 3.5 + 3.0 * extreme_t * extreme_t * (3.0 - 2.0 * extreme_t);
    let boost = (ratio / display_ratio).min(cap);
    let original = bodies[small].unwrap();
    let mut body = original;
    body.scale *= boost;
    body.presentation_boost *= boost;
    // Original source-bank overlays remain their literal world-unit size.
    // Keep the genuine native all-motion envelope and rebuild only the
    // registered source bank at its original literal world-unit size.
    if let Some((lo, hi)) = body.source_bank_bounds.as_mut() {
        let contact = Vec3::Y * body.support_y;
        *lo = contact + (*lo - contact) / boost;
        *hi = contact + (*hi - contact) / boost;
        let (native_lo, native_hi) = body.native_motion_bounds.unwrap_or((body.min, body.max));
        body.visual_bounds = Some((native_lo.min(*lo), native_hi.max(*hi)));
    }
    bodies[small] = Some(body);
    bodies
}

#[cfg(test)]
mod source_bank_envelope_tests {
    use super::*;

    #[test]
    fn send_out_envelope_contains_rig_and_full_bank_at_every_yaw_and_contact() {
        for support in [0.2, 0.6] {
            let mut authored = BattleBody::modeled(
                "TEST",
                Vec3::new(-0.3, 0.2, -0.2),
                Vec3::new(0.3, 1.0, 0.2),
                1.7,
            );
            authored.support_y = support;
            authored.visual_bounds = Some((Vec3::new(-0.5, 0.1, -0.4), Vec3::new(0.4, 1.3, 0.4)));
            let expanded = authored.with_source_card_envelope(1.2);
            assert_eq!(
                (
                    expanded.min,
                    expanded.max,
                    expanded.scale,
                    expanded.support_y,
                    expanded.reference_height
                ),
                (
                    authored.min,
                    authored.max,
                    authored.scale,
                    authored.support_y,
                    authored.reference_height
                )
            );
            assert_eq!(expanded, expanded.with_source_card_envelope(1.2));
            let (min, max) = expanded.visual_bounds.unwrap();
            let (rig_min, rig_max) = authored.visual_bounds.unwrap();
            assert!(min.cmple(rig_min).all() && max.cmpge(rig_max).all());
            let anchor = Vec3::new(3.0, 0.4, -2.0);
            let rotation = Quat::from_rotation_y(0.71);
            let model_pose = Transform {
                translation: anchor - Vec3::Y * support * authored.scale.y,
                rotation,
                scale: authored.scale,
            };
            for degree in 0..360 {
                let card_pose = Transform {
                    translation: anchor + Vec3::Y * 0.95,
                    rotation: Quat::from_rotation_y((degree as f32).to_radians()),
                    scale: Vec3::new(1.2, 1.0, 1.0),
                };
                for x in [-0.95, 0.95] {
                    for y in [-0.95, 0.95] {
                        let point = model_pose
                            .to_matrix()
                            .inverse()
                            .transform_point3(card_pose.transform_point(Vec3::new(x, y, 0.0)));
                        assert!(
                            point.cmpge(min - Vec3::splat(0.00001)).all()
                                && point.cmple(max + Vec3::splat(0.00001)).all()
                        );
                    }
                }
            }
        }
    }
}

/// Compact only an authored regional pair in the freestanding arena.
/// Measure the original neutral physical geometry, not the 1.9-unit source
/// picture bank. The latter still participates in every fit and separation
/// calculation. A large opponent anywhere in the pair retains the complete
/// established wide stage; missing/fallback models cannot guess a size.
fn compact_regional_pair(bodies: [Option<BattleBody>; 2]) -> f32 {
    let [Some(a), Some(b)] = bodies else {
        return 0.0;
    };
    if (!a.modeled && !a.human)
        || (!b.modeled && !b.human)
        || !(a.regional && b.regional || a.human && b.regional || b.human && a.regional)
    {
        return 0.0;
    }
    let span = |body: BattleBody| ((body.max - body.min) * body.scale).max_element();
    let largest = if a.human {
        span(b)
    } else if b.human {
        span(a)
    } else {
        span(a).max(span(b))
    };
    if !largest.is_finite() || largest <= 0.0 {
        return 0.0;
    }
    // Full compact framing for roughly knee-high partners; fade out before
    // maturing bodies approach human stature. Real proportions never change.
    let t = ((3.0 - largest) / 1.4).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Choose a low three-quarter portrait of a compact free-stage encounter.
/// The smaller participant is given foreground depth, not an enlarged rig.
/// Fit the entire animation/trainer and source-picture envelopes before
/// considering readability. Avoid a shot which stacks the silhouettes.
fn compact_stage_portrait(
    layout: &BattleSceneLayout,
    bodies: [Option<BattleBody>; 2],
    compact: f32,
) -> Option<BattleSceneLayout> {
    if compact < 0.35 {
        return None;
    }
    let [Some(a), Some(b)] = bodies else {
        return None;
    };
    let [Some(pa), Some(pb)] = layout.body_poses else {
        return None;
    };
    let span = |body: BattleBody| {
        let (min, max) = if body.human {
            body.visual_bounds.unwrap_or((body.min, body.max))
        } else {
            (body.min, body.max)
        };
        ((max - min) * body.scale).max_element()
    };
    let projected = |candidate: &BattleSceneLayout, body: BattleBody, pose: Transform| {
        let mut neutral = body;
        if !body.human {
            neutral.visual_bounds = None;
        }
        neutral
            .corners(pose)
            .into_iter()
            .map(candidate.projector(candidate.viewport))
            .fold(
                (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                |(lo, hi), p| (lo.min(p), hi.max(p)),
            )
    };
    let score = |candidate: &BattleSceneLayout| {
        let (al, ah) = projected(candidate, a, pa);
        let (bl, bh) = projected(candidate, b, pb);
        // All shots stay on the same side of the axis and keep both real
        // silhouettes separated; the smallest visible model sets the score.
        if ah.x + 0.045 > bl.x {
            return 0.;
        }
        let av = (ah - al).y;
        let bv = (bh - bl).y;
        av.min(bv) + 0.10 * (av + bv)
    };
    let mut best = layout.clone();
    let mut best_score = score(layout);
    let separation = span(a) / span(b).max(0.001);
    // Favor enemy depth when the player is taller (notably the actual
    // trainer-release/youngster fight); mirror if the player's partner is
    // smaller. Near-equal bodies receive balanced stage portraits.
    let yaw_bias = if separation > 1.25 {
        1.
    } else if separation < 0.8 {
        -1.
    } else {
        0.
    };
    let delta = layout.origins[1] - layout.origins[0];
    let axis = Vec3::new(delta.x, 0., delta.z).try_normalize()?;
    let points: Vec<_> = a.corners(pa).into_iter().chain(b.corners(pb)).collect();
    for yaw in [90., 102., 116., 128.] {
        let yaw = (90. + (yaw - 90.) * yaw_bias) * std::f32::consts::PI / 180.;
        for pitch in [15.0_f32, 20., 25.] {
            let elevation = pitch.to_radians();
            let horizontal = -axis * yaw.cos() + axis.cross(Vec3::Y) * yaw.sin();
            let back = horizontal * elevation.cos() + Vec3::Y * elevation.sin();
            let mut candidate = layout.clone();
            candidate.camera = Transform::from_translation(back).looking_at(Vec3::ZERO, Vec3::Y);
            // The old wide-stage distance is not a physical constraint.
            // Body and measured HUD bounds still determine the real minimum.
            candidate.distance = 4.75;
            if candidate.fit_anchored_camera(&points) {
                let value = score(&candidate);
                if value > best_score * 1.015 {
                    best_score = value;
                    best = candidate;
                }
            }
        }
    }
    (best.camera != layout.camera).then_some(best)
}

/// An extreme, real size contrast needs depth composition rather than a
/// telephoto shot centred on the giant's bounding box. Only freestanding
/// singles use this; retained map encounters cannot relocate their anchors.
fn disparate_stage_portrait(
    layout: &BattleSceneLayout,
    bodies: [Option<BattleBody>; 2],
) -> Option<BattleSceneLayout> {
    let [Some(a), Some(b)] = bodies else {
        return None;
    };
    if !a.modeled || !b.modeled || !a.regional || !b.regional || a.human || b.human {
        return None;
    }
    let span = |body: BattleBody| ((body.max - body.min) * body.scale).max_element();
    let sizes = [span(a), span(b)];
    let small = usize::from(sizes[1] < sizes[0]);
    let large = 1 - small;
    if !sizes[small].is_finite()
        || !sizes[large].is_finite()
        || sizes[small] <= 0.
        || sizes[large] / sizes[small] < 4.5
    {
        return None;
    }
    let bounds = |shot: &BattleSceneLayout, mut body: BattleBody, index: usize| {
        body.visual_bounds = None;
        let pose = shot.body_poses[index].expect("freestanding modeled pose");
        body.corners(pose)
            .into_iter()
            .map(shot.projector(shot.viewport))
            .fold(
                (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                |(lo, hi), p| (lo.min(p), hi.max(p)),
            )
    };
    let base = [bounds(layout, a, 0), bounds(layout, b, 1)];
    let base_small = (base[small].1 - base[small].0).y;
    let base_large = (base[large].1 - base[large].0).y;
    if base_small >= 0.065 || base_small <= 0. || base_large <= 0. {
        return None;
    }
    let axis = ((layout.origins[1] - layout.origins[0]) * Vec3::new(1., 0., 1.)).try_normalize()?;
    let mut best = None;
    let mut best_score = base_small;
    // Expanding the ring's existing scaled marks preserves each participant's
    // exact ground support and the intervening attack axis. Prefer minimal
    // enlargement: just enough depth for perspective to make the cone legible.
    for spacing in [1., 1.12, 1.28, 1.45] {
        for angle in [32.0_f32, 42., 52., 62., 72., 82.] {
            let yaw = (if small == 0 { angle } else { 180. - angle }).to_radians();
            for pitch in [8.0_f32, 12., 17., 22.] {
                let mut candidate = layout.clone();
                candidate.arena_scale *= spacing;
                for i in 0..2 {
                    let old = candidate.origins[i];
                    let origin = old * Vec3::new(spacing, 1., spacing);
                    let shift = origin - old;
                    candidate.origins[i] = origin;
                    candidate.hit_anchors[i] += shift;
                    candidate.body_poses[i].as_mut()?.translation += shift;
                }
                let back = (-axis * yaw.cos() + axis.cross(Vec3::Y) * yaw.sin())
                    * pitch.to_radians().cos()
                    + Vec3::Y * pitch.to_radians().sin();
                candidate.camera =
                    Transform::from_translation(back).looking_at(Vec3::ZERO, Vec3::Y);
                let points: Vec<_> = a
                    .corners(candidate.body_poses[0]?)
                    .into_iter()
                    .chain(b.corners(candidate.body_poses[1]?))
                    .collect();
                if !candidate.fit_asymmetric_portrait(&points) {
                    continue;
                }
                let measured = [bounds(&candidate, a, 0), bounds(&candidate, b, 1)];
                let small_height = (measured[small].1 - measured[small].0).y;
                let large_height = (measured[large].1 - measured[large].0).y;
                // Never accept crossed or overlapping portraits, an eye
                // below the floor, or a giant made illegible for the cone.
                if measured[0].1.x + 0.035 > measured[1].0.x || large_height < base_large * 0.90 {
                    continue;
                }
                let depths = candidate.origins.map(|p| {
                    (candidate.camera.rotation.inverse() * (candidate.camera.translation - p)).z
                });
                if depths[small] >= depths[large] || depths[small] <= 0. {
                    continue;
                }
                let score = small_height / (1. + 0.04 * (spacing - 1.));
                if score > best_score * 1.005 {
                    best_score = score;
                    // This is an asymmetric establishing shot, so a source-
                    // timed action must use the same frustum solver. An
                    // ordinary centred refit at exactly this angle otherwise
                    // changes depth and abruptly shrinks the foreground body.
                    // First hold the measured safe angle. Then widen the
                    // orbit only below, at this fixed physical ring spacing.
                    candidate.regional_portrait_arc = Some(RegionalPortraitArc {
                        min_yaw: yaw,
                        max_yaw: yaw,
                        min_elevation: pitch.to_radians(),
                        max_elevation: pitch.to_radians(),
                    });
                    best = Some(candidate);
                }
            }
        }
    }
    let mut best = best.filter(|_| best_score >= base_small * 1.15)?;
    let arc = best.regional_portrait_arc?;
    let yaw = arc.min_yaw;
    let elevation = arc.min_elevation;
    let fits = |angle: f32, pitch: f32| -> bool {
        let mut shot = best.clone();
        shot.regional_portrait_arc = None;
        let back = (-axis * angle.cos() + axis.cross(Vec3::Y) * angle.sin()) * pitch.cos()
            + Vec3::Y * pitch.sin();
        shot.camera = Transform::from_translation(back).looking_at(Vec3::ZERO, Vec3::Y);
        let points: Vec<_> = a
            .corners(shot.body_poses[0].unwrap())
            .into_iter()
            .chain(b.corners(shot.body_poses[1].unwrap()))
            .collect();
        if !shot.fit_asymmetric_portrait(&points) {
            return false;
        }
        let m = [bounds(&shot, a, 0), bounds(&shot, b, 1)];
        let depth = shot
            .origins
            .map(|p| (shot.camera.rotation.inverse() * (shot.camera.translation - p)).z);
        m[0].1.x + 0.035 <= m[1].0.x
            && (m[small].1 - m[small].0).y >= base_small * 1.10
            && (m[large].1 - m[large].0).y >= base_large * 0.90
            && depth[small] < depth[large]
    };
    // A small, coherent orbit is desirable; the dramatic depth composition
    // stays locked when the full animation bank leaves insufficient room.
    let step = 2.0_f32.to_radians();
    let low_pitch = (elevation - step).max(6.0_f32.to_radians());
    let lower = if fits(yaw - step, elevation) && fits(yaw - step, low_pitch) {
        yaw - step
    } else {
        yaw
    };
    let upper = if fits(yaw + step, elevation) && fits(yaw + step, low_pitch) {
        yaw + step
    } else {
        yaw
    };
    let pitch = if fits(lower, low_pitch) && fits(upper, low_pitch) {
        low_pitch
    } else {
        elevation
    };
    best.regional_portrait_arc = Some(RegionalPortraitArc {
        min_yaw: lower,
        max_yaw: upper,
        min_elevation: pitch,
        max_elevation: elevation,
    });
    Some(best)
}

/// A fixed, prevalidated orbit interval for a close regional command portrait.
/// It is selected once at the scene-layout key, not every animation frame.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RegionalPortraitArc {
    min_yaw: f32,
    max_yaw: f32,
    min_elevation: f32,
    max_elevation: f32,
}

/// Measured screen coverage of the neutral, physical model, not the larger
/// source picture or all-animation envelope. The latter still sets the
/// exact frustum fit. Use both axes, so a tall edge-on sculpture cannot
/// win merely for its vertical bounding-box extent.
fn neutral_screen_bounds(
    shot: &BattleSceneLayout,
    mut body: BattleBody,
    pose: Transform,
) -> (Vec2, Vec2) {
    body.visual_bounds = None;
    body.source_bank_bounds = None;
    body.corners(pose)
        .into_iter()
        .map(shot.projector(shot.viewport))
        .fold(
            (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
            |(lo, hi), p| (lo.min(p), hi.max(p)),
        )
}

/// Freestanding regional duels should read from behind the player's body
/// toward the opponent's frontal three-quarter aspect, not edge-on like a
/// pair of display cards. Choose a real camera, never rotate the creatures
/// toward the lens or move their attack/contact anchors. Extreme size
/// disparities remain the responsibility of the established foreground
/// perspective policy; this addresses the comparable-size real duel.
fn regional_command_portrait(
    layout: &BattleSceneLayout,
    bodies: [Option<BattleBody>; 2],
) -> Option<BattleSceneLayout> {
    let [Some(a), Some(b)] = bodies else {
        return None;
    };
    let [Some(pa), Some(pb)] = layout.body_poses else {
        return None;
    };
    if !a.modeled
        || !b.modeled
        || !a.regional
        || !b.regional
        || a.human
        || b.human
        || layout.viewport.x / layout.viewport.y < 1.2
    {
        return None;
    }
    let physical = |body: BattleBody| ((body.max - body.min) * body.scale).max_element();
    let (sa, sb) = (physical(a), physical(b));
    if !sa.is_finite() || !sb.is_finite() || sa.min(sb) <= 0. || sa.max(sb) / sa.min(sb) >= 4.5 {
        return None;
    }
    let axis = ((layout.origins[1] - layout.origins[0]) * Vec3::new(1., 0., 1.)).try_normalize()?;
    let points: Vec<_> = a.corners(pa).into_iter().chain(b.corners(pb)).collect();
    let old = layout.action_dolly(bodies, 0.70);
    let measure = |shot: &BattleSceneLayout| {
        [
            neutral_screen_bounds(shot, a, pa),
            neutral_screen_bounds(shot, b, pb),
        ]
    };
    let coverage = |r: (Vec2, Vec2)| {
        let d = r.1 - r.0;
        d.x * d.y
    };
    let old_measured = measure(&old);
    let old_area = old_measured.map(coverage);
    if old_area.iter().any(|v| !v.is_finite() || *v <= 0.) {
        return None;
    }
    let geometry = |yaw: f32, pitch: f32| -> Option<BattleSceneLayout> {
        let h = -axis * yaw.cos() + axis.cross(Vec3::Y) * yaw.sin();
        let back = h * pitch.cos() + Vec3::Y * pitch.sin();
        let mut candidate = layout.clone();
        candidate.camera = Transform::from_translation(back).looking_at(Vec3::ZERO, Vec3::Y);
        if !candidate.fit_asymmetric_portrait(&points) {
            return None;
        }
        let m = measure(&candidate);
        // Preserve ordered, distinct projections of the two neutral bodies.
        // A tiny positive gap is acceptable; neither silhouette is stacked.
        if m[0].1.x + 0.008 > m[1].0.x {
            return None;
        }
        // The camera must actually see the player's back and the enemy's
        // front. This is perspective from each contact, not only a yaw label.
        let player = (candidate.camera.translation - layout.origins[0]) * Vec3::new(1., 0., 1.);
        let enemy = (candidate.camera.translation - layout.origins[1]) * Vec3::new(1., 0., 1.);
        if player.try_normalize()?.dot(-axis) < 0.20 || enemy.try_normalize()?.dot(-axis) < 0.34 {
            return None;
        }
        Some(candidate)
    };
    let mut best: Option<(f32, BattleSceneLayout)> = None;
    // Lower eye-line makes the real head/crest, hands and open silhouettes
    // legible. The behind-player angle creates meaningful foreground depth.
    // Full bounds, not a hard-coded distance, set the closest viable shot.
    for degrees in [42.0_f32, 48., 54., 60., 66., 72.] {
        let yaw = degrees.to_radians();
        for pitch_degrees in [8.0_f32, 12., 16., 20., 24.] {
            let pitch = pitch_degrees.to_radians();
            let Some(mut shot) = geometry(yaw, pitch) else {
                continue;
            };
            let m = measure(&shot);
            if (0..2)
                .any(|i| (m[i].1 - m[i].0).y < (old_measured[i].1 - old_measured[i].0).y * 0.87)
            {
                continue;
            }
            let gain = [coverage(m[0]) / old_area[0], coverage(m[1]) / old_area[1]];
            let balanced = gain[0].min(gain[1]) >= 1.03 && (gain[0] + gain[1]) * 0.5 >= 1.14;
            // Intermediate size contrast: prioritise a visibly bigger small
            // foreground player over marginal extra giant coverage. This is
            // allowed only if the already smaller player's area increases
            // substantially and the opponent loses at most 4% of its area.
            // No ring enlargement or size/anchor shift is used here.
            let moderate = sb / sa >= 2.2
                && gain[0] >= 1.20
                && gain[1] >= 0.96
                && (m[0].1 - m[0].0).y >= (old_measured[0].1 - old_measured[0].0).y * 1.10;
            if !balanced && !moderate {
                continue;
            }
            // Choose a robust interval for source-timed action orbits. Each
            // lower/elevated corner is fit against the same full envelope;
            // keep the angle at the established shot if there's no headroom.
            let lo = (degrees - 3.).to_radians();
            let hi = (degrees + 10.).min(78.).to_radians();
            let min_pitch = (pitch_degrees - 6.).max(6.).to_radians();
            let lower = if geometry(lo, pitch).is_some() && geometry(lo, min_pitch).is_some() {
                lo
            } else {
                yaw
            };
            let upper = if geometry(hi, pitch).is_some() && geometry(hi, min_pitch).is_some() {
                hi
            } else {
                yaw
            };
            let min_elevation =
                if geometry(lower, min_pitch).is_some() && geometry(upper, min_pitch).is_some() {
                    min_pitch
                } else {
                    pitch
                };
            shot.regional_portrait_arc = Some(RegionalPortraitArc {
                min_yaw: lower,
                max_yaw: upper,
                min_elevation,
                max_elevation: pitch,
            });
            // Frontness has real visual value even when a near side view
            // would occupy a few more vertical pixels. Prefer both readable
            // subjects, not just the larger foreground body.
            let score = gain[0].min(gain[1]).sqrt()
                + 0.24 * (gain[0] + gain[1]).sqrt()
                + 0.34 * yaw.cos()
                + 0.03 * (1. - (pitch_degrees - 14.).abs() / 14.);
            if best.as_ref().is_none_or(|(old, _)| score > *old) {
                best = Some((score, shot));
            }
        }
    }
    best.map(|(_, shot)| shot)
}

/// Screen-space exclusion published by the production HUD after measuring its
/// real sprites. Cosmetic visibility does not shrink these stable reservations.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct BattleUiBounds {
    viewport: Vec2,
    safe_y: Vec2,
}
impl Default for BattleUiBounds {
    fn default() -> Self {
        Self {
            viewport: Vec2::ZERO,
            safe_y: Vec2::new(0.23, 0.75),
        }
    }
}
impl BattleUiBounds {
    pub fn reserve(&mut self, viewport: Vec2, top: f32, bottom: f32) {
        if !viewport.is_finite()
            || viewport.min_element() <= 0.0
            || !top.is_finite()
            || !bottom.is_finite()
            || top < 0.0
            || bottom > 1.0
            || bottom - top < 0.04
        {
            return;
        }
        let baseline = Vec2::new(top.max(0.23), bottom.min(0.75));
        let next = if baseline.y - baseline.x >= 0.04 {
            baseline
        } else {
            Vec2::new(top, bottom)
        };
        if self.viewport == viewport {
            let stable = Vec2::new(self.safe_y.x.max(next.x), self.safe_y.y.min(next.y));
            self.safe_y = if stable.y - stable.x >= 0.04 {
                stable
            } else {
                next
            };
        } else {
            self.viewport = viewport;
            self.safe_y = next;
        }
    }
    /// Reserve the measured space between self-contained Minnesota nameplates
    /// and commands. This also covers doubles with gauges flanking the menu.
    /// Preserve the largest reservation while source effects hide individual
    /// plates, so erasing glyphs cannot move the camera during a turn.
    pub fn reserve_modeled_panels(&mut self, viewport: Vec2, top: f32, bottom: f32) {
        if !viewport.is_finite() || viewport.min_element() <= 0.0
            || !top.is_finite() || !bottom.is_finite()
            || top < 0.0 || bottom > 1.0 || bottom - top < 0.04 {
            return;
        }
        // Preserve breathing room above the physical stage even on large
        // desktop windows, but do not reserve empty space below the top HUD.
        let next = Vec2::new(top.max(0.105), bottom.min(0.86));
        if next.y - next.x < 0.04 {return;}
        if self.viewport == viewport {
            let stable = Vec2::new(self.safe_y.x.max(next.x), self.safe_y.y.min(next.y));
            self.safe_y = if stable.y-stable.x>=0.04 {stable}else{next};
        } else {
            self.viewport=viewport;
            self.safe_y=next;
        }
    }

    pub(crate) fn for_viewport(&self, viewport: Vec2) -> Vec2 {
        if self.viewport == viewport {
            self.safe_y
        } else {
            Self::default().safe_y
        }
    }
}

/// Independently checked wide presentation of the very same retained stage.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RetainedSourceLens {
    camera: Transform,
    distance: f32,
    far: f32,
}

/// Shared render-only projection for actors, source OAM, rows and hit anchors.
/// Fits both neutral bodies; visible animation cues may direct the camera,
/// while transient offsets never resize or reposition an individual Pokémon.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct BattleSceneLayout {
    pub camera: Transform,
    pub far: f32,
    pub distance: f32,
    pub(crate) body_poses: [Option<Transform>; 2],
    pub(crate) origins: [Vec3; 2],
    pub(crate) trainer_setback: [f32; 2],
    /// Stagger the coaches once in the establishing view. A cut to the
    /// reverse angle must never drag a coach or a ball across the ground.
    pub(crate) trainer_right: Vec3,
    /// An isolated close-up draws just this partner. Keep every other rig
    /// posed on its mark so the following cut can reveal it immediately.
    pub(crate) portrait_subject: Option<usize>,
    pub(crate) hit_anchors: [Vec3; 2],
    pub(crate) arena_scale: f32,
    viewport: Vec2,
    safe_y: Vec2,
    regional_portrait_arc: Option<RegionalPortraitArc>,
    // Only a genuine freestanding modeled pair can use this tight idle fit.
    // The rendered posed skin is checked again after its actual update.
    native_crop_bounds: Option<[(Vec3, Vec3); 2]>,
    retained_source_lens: Option<RetainedSourceLens>,
}
impl Default for BattleSceneLayout {
    fn default() -> Self {
        let origins = [Vec3::new(-2.1, FLOOR_Y, 1.5), Vec3::new(2.1, FLOOR_Y, -1.5)];
        let camera =
            Transform::from_xyz(7.8, 6.3, 11.6).looking_at(Vec3::new(0.0, 0.80, 0.0), Vec3::Y);
        Self {
            camera,
            far: 100.0,
            distance: camera.translation.distance(Vec3::new(0.0, 0.80, 0.0)),
            body_poses: [None, None],
            trainer_setback: [1.55 * WORLD_UNITS_PER_METER; 2],
            trainer_right: *camera.right(),
            portrait_subject: None,
            origins,
            hit_anchors: origins.map(|p| p + Vec3::Y),
            arena_scale: 1.0,
            viewport: Vec2::new(16.0, 9.0),
            safe_y: Vec2::new(0.23, 0.75),
            regional_portrait_arc: None,
            native_crop_bounds: None,
            retained_source_lens: None,
        }
    }
}
impl BattleSceneLayout {
    /// Fit every occupied lane with the same projection used by singles.
    pub(crate) fn fit_formation(
        &mut self,
        viewport: Vec2,
        bounds: &BattleUiBounds,
        points: &[Vec3],
        regional: bool,
    ) {
        if viewport.is_finite() && viewport.min_element() > 0. {
            self.viewport = viewport;
        }
        self.safe_y = bounds.for_viewport(self.viewport);
        self.distance = 1.;
        if regional {
            self.fit_trainer_formation(points);
        } else {
            self.fit_camera(points);
        }
    }

    /// A four-station native rig fit uses the same HUD frustum solver as
    /// singles, not the oversized legacy trainer/card rectangle.
    pub(crate) fn fit_native_formation(&mut self, points:&[Vec3])->bool {
        self.fit_asymmetric_portrait(points)
    }

    pub(crate) fn for_bodies(bodies: [Option<BattleBody>; 2], viewport: Vec2) -> Self {
        Self::for_free_stage(bodies, viewport, true)
    }

    /// Production freestanding singles: use actual HUD bounds before choosing
    /// a physical foreground portrait. Existing anchored layouts never call this.
    pub(crate) fn for_free_stage_with_ui(
        bodies: [Option<BattleBody>; 2],
        viewport: Vec2,
        safe_y: Vec2,
    ) -> Self {
        let base = Self::for_bodies(bodies, viewport).reserve_ui(bodies, safe_y);
        disparate_stage_portrait(&base, bodies)
            .or_else(|| regional_command_portrait(&base, bodies))
            .unwrap_or(base)
    }

    /// Movie-style native command composition. Fit the tworeal idle model
    /// envelopes rather than the union of every attack and a legacy-size
    /// picture bank. The native 3D actors still occupy their actual sizes.
    pub(crate) fn native_command_portrait(
        &self,
        bodies: [Option<BattleBody>; 2],
        idle_bounds: [(Vec3, Vec3); 2],
    ) -> Option<Self> {
        self.native_command_portrait_boxes(bodies, idle_bounds, [&[], &[]])
    }
    pub(crate) fn native_command_portrait_boxes(
        &self,
        bodies: [Option<BattleBody>; 2],
        idle_bounds: [(Vec3, Vec3); 2],
        boxes: [&[(Vec3, Vec3)]; 2],
    ) -> Option<Self> {
        let [Some(a), Some(b)] = bodies else {
            return None;
        };
        if [a, b].iter().any(|b| !b.modeled || !b.regional || b.human)
            || self.viewport.x / self.viewport.y < 1.2
        {
            return None;
        }
        let mut idle = [a, b];
        for i in 0..2 {
            idle[i].visual_bounds = Some(idle_bounds[i]);
            idle[i].source_bank_bounds = None;
        }
        let span = |body: BattleBody| ((body.max - body.min) * body.scale).max_element();
        let size = [span(a), span(b)];
        let small = usize::from(size[1] < size[0]);
        let large = 1 - small;
        let ratio = size[large] / size[small];
        let physical_ratio =
            ratio * [a, b][small].presentation_boost / [a, b][large].presentation_boost;
        let extreme = physical_ratio >= 4.5;
        let axis = ((self.origins[1] - self.origins[0]) * Vec3::new(1., 0., 1.)).try_normalize()?;
        let area = |r: (Vec2, Vec2)| {
            let d = r.1 - r.0;
            d.x * d.y
        };
        let measure = |shot: &Self| {
            [
                neutral_screen_bounds(shot, a, shot.body_poses[0].unwrap()),
                neutral_screen_bounds(shot, b, shot.body_poses[1].unwrap()),
            ]
        };
        let before = measure(self);
        let before_height = before.map(|r| (r.1 - r.0).y);
        let before_area = before.map(area);
        let mut best: Option<(f32, Self)> = None;
        // Extra physical ring spacing is reserved solely for a real size
        // disparity and creates genuine depth beside the small foreground
        // body. Comparable combatants keep the exact existing positions.
        let spacings: &[f32] = if extreme {
            &[1., 1.15, 1.35, 1.6, 1.9, 2.15]
        } else {
            &[1.]
        };
        for &spacing in spacings {
            for degrees in [24.0_f32, 30., 36., 42., 48., 54., 60., 66., 72., 78.] {
                let yaw = if extreme && small == 1 {
                    (180. - degrees).to_radians()
                } else {
                    degrees.to_radians()
                };
                for degrees in [6.0_f32, 10., 14., 18., 22.] {
                    let pitch = degrees.to_radians();
                    let mut c = self.clone();
                    c.regional_portrait_arc = None;
                    c.arena_scale *= spacing;
                    for i in 0..2 {
                        let old = c.origins[i];
                        let new = old * Vec3::new(spacing, 1., spacing);
                        let shift = new - old;
                        c.origins[i] = new;
                        c.hit_anchors[i] += shift;
                        c.body_poses[i].as_mut()?.translation += shift;
                    }
                    let mut points =
                        Vec::with_capacity((boxes[0].len() + boxes[1].len()).max(2) * 8);
                    for i in 0..2 {
                        let pose = c.body_poses[i]?;
                        if boxes[i].is_empty() {
                            points.extend(idle[i].corners(pose));
                        } else {
                            for &bound in boxes[i] {
                                let mut body = idle[i];
                                body.visual_bounds = Some(bound);
                                points.extend(body.corners(pose));
                            }
                        }
                    }
                    let back = (-axis * yaw.cos() + axis.cross(Vec3::Y) * yaw.sin()) * pitch.cos()
                        + Vec3::Y * pitch.sin();
                    c.camera = Transform::from_translation(back).looking_at(Vec3::ZERO, Vec3::Y);
                    if !c.fit_asymmetric_portrait(&points) {
                        continue;
                    }
                    let m = measure(&c);
                    let heights = m.map(|r| (r.1 - r.0).y);
                    let areas = m.map(area);
                    if m[0].1.x + 0.014 > m[1].0.x || heights[large] < before_height[large] * 0.98 {
                        continue;
                    }
                    let depths = c
                        .origins
                        .map(|p| (c.camera.rotation.inverse() * (c.camera.translation - p)).z);
                    if extreme && depths[small] >= depths[large] {
                        continue;
                    }
                    let player = (c.camera.translation - c.origins[0]) * Vec3::new(1., 0., 1.);
                    let enemy = (c.camera.translation - c.origins[1]) * Vec3::new(1., 0., 1.);
                    if (!extreme || small == 0)
                        && (player.try_normalize()?.dot(-axis) < 0.18
                            || enemy.try_normalize()?.dot(-axis) < 0.25)
                    {
                        continue;
                    }
                    let gains = [areas[0] / before_area[0], areas[1] / before_area[1]];
                    if extreme {
                        // The unscaled comparison demanded +25% from camera
                        // alone. A deliberate presentation boost has already
                        // made the foreground model legible; judge the new
                        // lens on preserving that real gain and foreground
                        // depth rather than requiring a further +25% from an
                        // already tight stage. The native receipt compares
                        // against the original canonical stage below.
                        let boosted = [a, b][small].presentation_boost > 1.;
                        let minimum = if boosted { 1.0 } else { 1.25 };
                        if heights[small] < before_height[small] * minimum || gains[small] < minimum
                        {
                            continue;
                        }
                    } else {
                        let balanced =
                            gains[0].min(gains[1]) >= 1.08 && (gains[0] + gains[1]) * 0.5 >= 1.18;
                        let clear = heights[0] >= before_height[0] * 1.08
                            && heights[1] >= before_height[1] * 0.98
                            && gains[0] >= 1.08
                            && gains[1] >= 0.96;
                        if !balanced && !clear {
                            continue;
                        }
                    }
                    // A large silhouette needs real vertical coverage, not
                    // just a wider side view. Prefer a compact lens subject
                    // pair with enough distinct screen space for the opponent.
                    let score = if extreme {
                        heights[small] * 5. + heights[large] * 1.3 + 0.08 * yaw.cos().abs()
                            - 0.035 * (spacing - 1.)
                    } else {
                        heights[0].min(heights[1]) * 2. + heights[0] + heights[1] + 0.14 * yaw.cos()
                    };
                    c.native_crop_bounds = Some(idle_bounds);
                    c.regional_portrait_arc = Some(RegionalPortraitArc {
                        min_yaw: yaw,
                        max_yaw: yaw,
                        min_elevation: pitch,
                        max_elevation: pitch,
                    });
                    if best.as_ref().is_none_or(|(s, _)| score > *s) {
                        best = Some((score, c));
                    }
                }
            }
        }
        best.map(|(_, c)| c)
    }
    pub(crate) fn has_native_crop(&self) -> bool {
        self.native_crop_bounds.is_some()
    }
    pub(crate) fn has_retained_motion_lens(&self) -> bool {
        self.retained_source_lens.is_some()
    }
    // A source card or trainer envelope must never be mistaken for the
    // real native rig. Accept only two measured animated Northstar models.
    fn retained_motion_bodies(bodies: [Option<BattleBody>; 2]) -> Option<[Option<BattleBody>;2]> {
        let mut chosen = bodies;
        for entry in &mut chosen {
            let body = entry.as_mut()?;
            if !body.regional || !body.modeled || body.human || body.source_bank_bounds.is_none() {return None;}
            let (lo,hi)=body.native_motion_bounds?;
            if !lo.is_finite() || !hi.is_finite() || !lo.cmple(body.min).all() || !hi.cmpge(body.max).all()
                || (hi-lo).min_element()<=0. || (lo==body.min && hi==body.max) {return None;}
            body.visual_bounds=Some((lo,hi));
            body.source_bank_bounds=None;
        }
        Some(chosen)
    }
    pub(crate) fn active_fit_bodies(&self,bodies:[Option<BattleBody>;2])->Option<[Option<BattleBody>;2]> {
        if self.has_retained_motion_lens() {Self::retained_motion_bodies(bodies)}else{Some(bodies)}
    }
    /// A full source-camera scene has already passed all authentic terrain,
    /// bank/trainer, body and shadow checks. Try a second lens at the exact
    /// same opposing contact poses for the independently measured full rig
    /// motion. The terrain owner must also prove that closer view. No idle
    /// shortcut, enlarged species, moved stage, or changed source anchors.
    pub(crate) fn retained_motion_portrait(&self,bodies:[Option<BattleBody>;2])->Option<Self> {
        if self.has_retained_motion_lens() || self.has_native_crop() {return None;}
        let native=Self::retained_motion_bodies(bodies)?;
        let points = self.pair_corners(native)?;
        let mut next=self.clone();
        if !next.fit_asymmetric_portrait(points.as_flattened()) || next.distance>=self.distance {return None;}
        next.retained_source_lens=Some(RetainedSourceLens{camera:self.camera,distance:self.distance,far:self.far});
        Some(next)
    }

    /// Remain on the very same composition when a legacy source-picture
    /// row is captured, reserving its complete original safety envelope.
    pub(crate) fn native_source_safety(&self, bodies: [Option<BattleBody>; 2]) -> Self {
        let mut c = self.clone();
        c.native_crop_bounds = None;
        c.regional_portrait_arc = None;
        // Return the literal wide view already proven at this same stage.
        // A second unconstrained refit could expose a missing map edge.
        if let Some(lens)=c.retained_source_lens.take() {
            c.camera=lens.camera;c.distance=lens.distance;c.far=lens.far;
            return c;
        }
        let points: Vec<_> = bodies
            .into_iter()
            .zip(c.body_poses)
            .filter_map(|(b, p)| Some(b?.corners(p?)))
            .flatten()
            .collect();
        if !c.fit_asymmetric_portrait(&points) {
            c.fit_camera(&points);
        }
        c
    }
    /// Actual current posed geometry from skinning is the authoritative
    /// action safety check. Keep the quiet portrait fixed unless the current
    /// animation approaches its crop. Only translate the camera; never
    /// adjust the world poses or hit/source registration anchors.
    pub(crate) fn protect_native_crop(&self, points: &[Vec3]) -> Self {
        if self.native_crop_bounds.is_none() || points.is_empty() {
            return self.clone();
        }
        let fits = |layout: &Self| {
            let project = layout.projector(layout.viewport);
            let rotation = layout.camera.rotation.inverse();
            points.iter().all(|&p| {
                let uv = project(p);
                let depth = (rotation * (layout.camera.translation - p)).z;
                uv.is_finite()
                    && depth > 0.20
                    && (0.09..=0.91).contains(&uv.x)
                    && (layout.safe_y.x + 0.005..=layout.safe_y.y - 0.005).contains(&uv.y)
            })
        };
        if fits(self) {
            return self.clone();
        }
        let mut c = self.clone();
        if !c.fit_asymmetric_portrait(points) || !fits(&c) {
            return self.clone();
        }
        // The least camera translation crossing the safe frustum boundary
        // varies continuously with the actually sampled animation. Avoid a
        // sudden whole-envelope zoom when a wrist just touches the margin.
        let mut best = c.clone();
        let mut lo = 0.;
        let mut hi = 1.;
        for _ in 0..14 {
            let t = (lo + hi) * 0.5;
            let mut probe = self.clone();
            probe.camera.translation = self.camera.translation.lerp(c.camera.translation, t);
            probe.distance = self.distance + (c.distance - self.distance) * t;
            probe.far = self.far.max(c.far);
            if fits(&probe) {
                best = probe;
                hi = t;
            } else {
                lo = t;
            }
        }
        best
    }

    fn for_free_stage(
        bodies: [Option<BattleBody>; 2],
        viewport: Vec2,
        compact_enabled: bool,
    ) -> Self {
        let mut layout = Self::default();
        let viewport = if viewport.is_finite() && viewport.min_element() > 0.0 {
            viewport
        } else {
            layout.viewport
        };
        layout.viewport = viewport;
        let axis = (layout.origins[1] - layout.origins[0]).normalize();
        let camera_yaw = Vec3::new(7.8, 0.0, 11.6).normalize();
        let rotations: [Quat; 2] = std::array::from_fn(|i| {
            if bodies[i].is_some_and(|body| !body.modeled) {
                return layout.camera.rotation;
            }
            let regional = bodies[i].is_some_and(|body| body.regional || body.authored_forward_yaw != 0.);
            let opponent = axis * if i == 0 { 1.0 } else { -1.0 };
            // Northstar battles are a duel, not two catalog portraits.
            // Keep the body axis directly across the real attack lane.
            // Legacy models retain their established oblique presentation.
            let facing = if regional {
                opponent
            } else {
                opponent.lerp(camera_yaw, 0.15).normalize()
            };
            let heading = facing.x.atan2(facing.z);
            Quat::from_rotation_y(bodies[i].map_or(heading, |body| body.yaw_towards(heading)))
        });
        let radii: [f32; 2] = std::array::from_fn(|i| {
            bodies[i].map_or(0.0, |body| {
                let pose = Transform {
                    rotation: rotations[i],
                    scale: body.scale,
                    ..default()
                };
                body.corners(pose)
                    .iter()
                    .map(|point| point.dot(axis).abs())
                    .fold(0.0, f32::max)
            })
        });
        let compact = if compact_enabled {
            compact_regional_pair(bodies)
        } else {
            0.0
        };
        let separation = (DEFAULT_SEPARATION * (1.0 - 0.46 * compact))
            .max(radii[0] + radii[1] + 1.2 - 0.55 * compact);
        let origin_scale = separation / DEFAULT_SEPARATION;
        // Small models occupy closer presentation marks; the surrounding
        // terrain, trees, props and stage are not miniature-scaled with them.
        // Large models still expand the arena exactly as before.
        layout.arena_scale = origin_scale.max(1.0);
        layout.origins = layout
            .origins
            .map(|p| Vec3::new(p.x * origin_scale, p.y, p.z * origin_scale));
        let mut points = Vec::with_capacity(16);
        for i in 0..2 {
            let Some(body) = bodies[i] else {
                continue;
            };
            let pose = Transform {
                translation: layout.origins[i]
                    - rotations[i] * (Vec3::Y * body.support_y * body.scale.y),
                rotation: rotations[i],
                scale: body.scale,
            };
            layout.body_poses[i] = Some(pose);
            let center = (body.min + body.max) * 0.5;
            layout.hit_anchors[i] = pose.transform_point(Vec3::new(
                center.x,
                body.min.y + body.reference_height * 0.5,
                center.z,
            ));
            points.extend(body.corners(pose));
        }
        if points.is_empty() {
            return layout;
        }
        // The freestanding Northstar ring has clear sightlines. Start closer
        // and let the two body envelopes and measured HUD push the camera back
        // as needed. Encounters anchored to a map have their own camera fit.
        if bodies.iter().flatten().any(|body| body.regional) {
            layout.distance = 9.75 - 2.75 * compact;
        }
        layout.fit_camera(&points);
        if let Some(portrait) = compact_stage_portrait(&layout, bodies, compact) {
            return portrait;
        }
        layout
    }

    pub(crate) fn reserve_ui(mut self, bodies: [Option<BattleBody>; 2], safe_y: Vec2) -> Self {
        self.safe_y = safe_y;
        let mut points = [[Vec3::ZERO; 8]; 2];
        let mut count = 0;
        for (body, pose) in bodies.into_iter().zip(self.body_poses) {
            if let Some((body, pose)) = body.zip(pose) {
                points[count] = body.corners(pose);
                count += 1;
            }
        }
        if count != 0 {
            self.fit_camera(points[..count].as_flattened());
        }
        self
    }

    /// Fit a modeled pair to exact map support points. Geometry that cannot
    /// occupy those points is ineligible; this never expands the corridor or
    /// changes a participant's physical scale. Terrain support is checked by
    /// the caller, independently of this render-only geometry validation.
    pub(crate) fn for_anchored_bodies(
        bodies: [Option<BattleBody>; 2],
        anchors: [Vec3; 2],
        viewport: Vec2,
    ) -> Option<Self> {
        Self::for_retained_bodies(bodies, anchors, viewport, false, None, |_| true)
    }

    /// Sprite art may stand on checked land without claiming a physical model.
    /// Its axis-aligned envelope encloses every upright billboard rotation.
    pub(crate) fn for_map_bodies(
        bodies: [Option<BattleBody>; 2],
        anchors: [Vec3; 2],
        viewport: Vec2,
    ) -> Option<Self> {
        Self::for_retained_bodies(bodies, anchors, viewport, true, None, |_| true)
    }

    /// Reject alternate placements on unsupported terrain before doing either
    /// camera fit. The footprint and both fits share the exact animated boxes.
    pub(crate) fn for_supported_map_bodies(
        bodies: [Option<BattleBody>; 2],
        anchors: [Vec3; 2],
        viewport: Vec2,
        safe_y: Vec2,
        supported: impl FnOnce(&[[Vec3; 8]; 2]) -> bool,
    ) -> Option<Self> {
        Self::for_retained_bodies(bodies, anchors, viewport, true, Some(safe_y), supported)
    }

    fn for_retained_bodies(
        bodies: [Option<BattleBody>; 2],
        anchors: [Vec3; 2],
        viewport: Vec2,
        allow_cards: bool,
        safe_y: Option<Vec2>,
        supported: impl FnOnce(&[[Vec3; 8]; 2]) -> bool,
    ) -> Option<Self> {
        if !viewport.is_finite()
            || viewport.min_element() <= 0.0
            || anchors.iter().any(|anchor| !anchor.is_finite())
        {
            return None;
        }
        let bodies = [bodies[0]?, bodies[1]?];
        let valid_bounds = |min: Vec3, max: Vec3| {
            min.is_finite()
                && max.is_finite()
                && (max - min).is_finite()
                && (max - min).min_element() > 0.0
        };
        for body in &bodies {
            if (!body.modeled && !allow_cards)
                || !valid_bounds(body.min, body.max)
                || !body.scale.is_finite()
                || body.scale.min_element() <= 0.0
                || !body.reference_height.is_finite()
                || body.reference_height <= 0.0
                || body.reference_height > (body.max - body.min).y
                || !body.support_y.is_finite()
                || body.support_y < body.min.y
                || body.support_y > body.max.y
            {
                return None;
            }
            if let Some((min, max)) = body.visual_bounds {
                // An animation envelope includes the neutral pose too. An
                // incomplete envelope cannot prove the fixed pair will fit.
                if !valid_bounds(min, max)
                    || !min.cmple(body.min).all()
                    || !max.cmpge(body.max).all()
                {
                    return None;
                }
            }
        }
        let delta = anchors[1] - anchors[0];
        let corridor = Vec3::new(delta.x, 0.0, delta.z);
        let separation = corridor.length();
        if !delta.is_finite() || !separation.is_finite() || separation <= 0.0001 {
            return None;
        }
        let axis = corridor / separation;
        let poses: [Transform; 2] = std::array::from_fn(|i| {
            let facing = axis * if i == 0 { 1.0 } else { -1.0 };
            let rotation = if bodies[i].modeled {
                Quat::from_rotation_y(bodies[i].yaw_towards(facing.x.atan2(facing.z)))
            } else {
                Quat::IDENTITY
            };
            Transform {
                translation: anchors[i]
                    - rotation * (Vec3::Y * bodies[i].support_y * bodies[i].scale.y),
                rotation,
                scale: bodies[i].scale,
            }
        });
        let corners: [[Vec3; 8]; 2] = std::array::from_fn(|i| bodies[i].corners(poses[i]));
        if corners.iter().flatten().any(|point| !point.is_finite()) {
            return None;
        }
        // These boxes only rotate around Y, so Y and each box's horizontal
        // edge normals are the complete separating-axis test. Using the full
        // animated boxes catches wing/limb collisions as well as neutral ones.
        let separated = [
            Vec3::Y,
            poses[0].rotation * Vec3::X,
            poses[0].rotation * Vec3::Z,
            poses[1].rotation * Vec3::X,
            poses[1].rotation * Vec3::Z,
        ]
        .into_iter()
        .any(|axis| {
            let intervals = corners.map(|points| {
                points
                    .iter()
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(min, max), point| {
                        let position = point.dot(axis);
                        (min.min(position), max.max(position))
                    })
            });
            intervals[0].1 < intervals[1].0 || intervals[1].1 < intervals[0].0
        });
        if !separated || !supported(&corners) {
            return None;
        }
        let mut layout = Self {
            origins: anchors,
            body_poses: poses.map(Some),
            viewport,
            // Look along the actual encounter corridor from behind the player.
            // A global diagonal looked through Route36's neighboring crowns.
            // Keep a small side angle, without moving either authentic anchor.
            camera: Transform::from_translation(
                -axis * 11.6 + Vec3::Y * 13.0 + Vec3::Y.cross(-axis) * 1.5,
            )
            .looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        };
        layout.hit_anchors = std::array::from_fn(|i| {
            let center = (bodies[i].min + bodies[i].max) * 0.5;
            poses[i].transform_point(Vec3::new(
                center.x,
                bodies[i].min.y + bodies[i].reference_height * 0.5,
                center.z,
            ))
        });
        let points = corners.as_flattened();
        if !layout.fit_anchored_camera(points) {
            return None;
        }
        if let Some(safe_y) = safe_y {
            layout.safe_y = safe_y;
            layout.fit_camera(points);
        }
        Some(layout)
    }

    /// Stage the pair across the frame at similar depth, while preserving
    /// physical size, exact support, facing and the full animation envelope.
    /// The terrain consumer must still prove this camera's complete frustum.
    pub(crate) fn three_quarter_camera(&self, bodies: [Option<BattleBody>; 2]) -> Option<Self> {
        let delta = self.origins[1] - self.origins[0];
        let axis = Vec3::new(delta.x, 0.0, delta.z).try_normalize()?;
        let mut points = Vec::with_capacity(16);
        for (body, pose) in bodies.into_iter().zip(self.body_poses) {
            points.extend(body?.corners(pose?));
        }
        if points.iter().any(|point| !point.is_finite()) {
            return None;
        }
        let yaw = 80.0_f32.to_radians();
        let elevation = 35.0_f32.to_radians();
        let horizontal = -axis * yaw.cos() + axis.cross(Vec3::Y) * yaw.sin();
        let back = horizontal * elevation.cos() + Vec3::Y * elevation.sin();
        let mut candidate = self.clone();
        candidate.camera = Transform::from_translation(back).looking_at(Vec3::ZERO, Vec3::Y);
        // The old orientation's fitted distance must not constrain this view.
        candidate.distance = Self::default().distance;
        candidate.fit_anchored_camera(&points).then_some(candidate)
    }

    /// Refit a battle shot without moving, turning or resizing either body.
    /// The terrain owner still validates this shot against the literal map.
    pub(crate) fn battle_shot(
        &self,
        bodies: [Option<BattleBody>; 2],
        yaw: f32,
        elevation: f32,
    ) -> Option<Self> {
        if !yaw.is_finite() || !elevation.is_finite() {
            return None;
        }
        if self.has_native_crop() {
            return Some(self.clone());
        }
        let bodies=self.active_fit_bodies(bodies)?;
        let delta = self.origins[1] - self.origins[0];
        let axis = Vec3::new(delta.x, 0.0, delta.z).try_normalize()?;
        let corners = self.pair_corners(bodies)?;
        let points = corners.as_flattened();
        let (yaw, elevation) = self.regional_portrait_arc.map_or((yaw, elevation), |arc| {
            (
                yaw.clamp(arc.min_yaw, arc.max_yaw),
                elevation.clamp(arc.min_elevation, arc.max_elevation),
            )
        });
        let horizontal = -axis * yaw.cos() + axis.cross(Vec3::Y) * yaw.sin();
        let back = horizontal * elevation.cos() + Vec3::Y * elevation.sin();
        let mut candidate = self.clone();
        candidate.camera = Transform::from_translation(back).looking_at(Vec3::ZERO, Vec3::Y);
        if self.regional_portrait_arc.is_some() {
            // The establishing shot is the same asymmetric frustum solve.
            // Reusing it eliminates a close-command -> wide-action jump on
            // the first source-timed frame, without reducing any envelope.
            candidate
                .fit_asymmetric_portrait(points)
                .then_some(candidate)
        } else {
            candidate.distance = self.distance;
            candidate.fit_anchored_camera(points).then_some(candidate)
        }
    }

    fn pair_corners(&self, bodies: [Option<BattleBody>; 2]) -> Option<[[Vec3; 8]; 2]> {
        Some([
            bodies[0]?.corners(self.body_poses[0]?),
            bodies[1]?.corners(self.body_poses[1]?),
        ])
    }

    /// A source-timed action may dolly closer than the establishing distance.
    /// Fit the real full animated and picture-bank envelopes, preserve both
    /// world-space hit anchors and do not resize or move either participant.
    /// At the end of the cue its angular caller returns the original camera.
    pub(crate) fn action_dolly(&self, bodies: [Option<BattleBody>; 2], strength: f32) -> Self {
        let Some(bodies)=self.active_fit_bodies(bodies) else {return self.clone();};
        let [Some(a), Some(b)] = bodies else {
            return self.clone();
        };
        if self.has_native_crop() {
            return self.clone();
        }
        if !strength.is_finite()
            || strength <= 0.0
            || !a.modeled
            || !b.modeled
            || !(a.regional || a.human)
            || !(b.regional || b.human)
        {
            return self.clone();
        }
        let [Some(pa), Some(pb)] = self.body_poses else {
            return self.clone();
        };
        let corners = [a.corners(pa), b.corners(pb)];
        let points = corners.as_flattened();
        // Solve actual camera-local frustum inequalities instead of inheriting
        // the wide command-shot distance as a hard lower bound.
        let mut tight = self.clone();
        if !tight.fit_asymmetric_portrait(points) || tight.distance >= self.distance {
            return self.clone();
        }
        let mut candidate = self.clone();
        // Camera translation, not model dimensions, makes the action larger.
        // Both endpoints meet the same frustum inequalities; blend in camera
        // space at a fixed rotation and verify the full envelopes once more.
        let blend = strength.clamp(0.0, 1.0);
        candidate.camera.translation = self
            .camera
            .translation
            .lerp(tight.camera.translation, blend);
        candidate.distance = self.distance + (tight.distance - self.distance) * blend;
        candidate.far = self.far.max(tight.far);
        let project = candidate.projector(candidate.viewport);
        if candidate.camera.translation.y < FLOOR_Y + 0.65
            || points.iter().any(|p| {
                let uv = project(*p);
                !uv.is_finite()
                    || !(0.0899..=0.9101).contains(&uv.x)
                    || !(candidate.safe_y.x..=candidate.safe_y.y).contains(&uv.y)
            })
        {
            return self.clone();
        }
        let projection = candidate.source_projection(candidate.viewport);
        if !projection.is_finite() || !projection.inverse().is_finite() {
            return self.clone();
        }
        // A generous shared frame must not become an overlapping or crossed
        // portrait. Compare projected neutral geometry, not billboard sizes.
        let measure = |shot: &Self, mut body: BattleBody, pose: Transform| {
            body.visual_bounds = None;
            body.source_bank_bounds = None;
            body.corners(pose)
                .into_iter()
                .map(shot.projector(shot.viewport))
                .fold(
                    (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                    |(lo, hi), p| (lo.min(p), hi.max(p)),
                )
        };
        let old = [measure(self, a, pa), measure(self, b, pb)];
        let new = [measure(&candidate, a, pa), measure(&candidate, b, pb)];
        let left = usize::from(old[1].0.x < old[0].0.x);
        let right = 1 - left;
        if new[left].1.x + 0.015 > new[right].0.x
            || (0..2).any(|i| (new[i].1.y - new[i].0.y) + 0.0001 < old[i].1.y - old[i].0.y)
        {
            return self.clone();
        }
        candidate
    }

    /// Open modeled silhouettes slightly toward the establishing camera while
    /// keeping the opponent as their primary facing direction. This changes
    /// no feet, physical size or source art, and is fixed for the whole shot.
    pub(crate) fn readable_facing(&self, bodies: [Option<BattleBody>; 2]) -> Option<Self> {
        if !bodies
            .iter()
            .flatten()
            .any(|body| body.modeled && !body.regional && body.authored_forward_yaw == 0.)
        {
            return None;
        }
        let axis =
            ((self.origins[1] - self.origins[0]) * Vec3::new(1.0, 0.0, 1.0)).try_normalize()?;
        let mut candidate = self.clone();
        let mut corners = [[Vec3::ZERO; 8]; 2];
        for index in 0..2 {
            let body = bodies[index]?;
            let mut pose = self.body_poses[index]?;
            if body.modeled && !body.regional && body.authored_forward_yaw == 0. {
                let viewer = ((self.camera.translation - self.origins[index])
                    * Vec3::new(1.0, 0.0, 1.0))
                .try_normalize()?;
                let opponent = axis * if index == 0 { 1.0 } else { -1.0 };
                // Keep the opponent as the main facing direction while
                // exposing enough of the face for a low three-quarter shot.
                // A near-profile view hides eyes on round-headed models.
                let facing = opponent.lerp(viewer, 0.35).normalize();
                pose.rotation = Quat::from_rotation_y(facing.x.atan2(facing.z));
                pose.translation =
                    self.origins[index] - pose.rotation * (Vec3::Y * body.support_y * body.scale.y);
                candidate.body_poses[index] = Some(pose);
                let center = (body.min + body.max) * 0.5;
                candidate.hit_anchors[index] = pose.transform_point(Vec3::new(
                    center.x,
                    body.min.y + body.reference_height * 0.5,
                    center.z,
                ));
            }
            corners[index] = body.corners(pose);
        }
        let intervals = corners.map(|points| {
            points
                .into_iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(min, max), point| {
                    let value = point.dot(axis);
                    (min.min(value), max.max(value))
                })
        });
        if intervals[0].1 >= intervals[1].0 {
            return None;
        }
        candidate
            .fit_anchored_camera(corners.as_flattened())
            .then_some(candidate)
    }

    /// Set a readable portrait pose once for the establishing shot.
    /// Choose the nearer front/back side while retaining the opponent-facing
    /// hemisphere. Other participants keep their original poses.
    pub(crate) fn readable_portraits(&self, bodies: [Option<BattleBody>; 2]) -> Option<Self> {
        if !bodies.iter().flatten().any(|body| body.glyph_plane) {
            return Some(self.clone());
        }
        let axis = ((self.origins[1] - self.origins[0]) * Vec3::new(1., 0., 1.)).try_normalize()?;
        let mut candidate = self.clone();
        let mut corners = Vec::new();
        for index in 0..2 {
            let body = bodies[index]?;
            let mut pose = self.body_poses[index]?;
            if body.modeled && body.glyph_plane && body.authored_forward_yaw == 0. {
                let viewer = ((self.camera.translation - self.origins[index])
                    * Vec3::new(1., 0., 1.))
                .try_normalize()?;
                let opponent = axis * if index == 0 { 1. } else { -1. };
                let nearest = viewer * if viewer.dot(opponent) < 0. { -1. } else { 1. };
                let facing = opponent.lerp(nearest, 0.45).normalize();
                pose.rotation = Quat::from_rotation_y(facing.x.atan2(facing.z));
                pose.translation =
                    self.origins[index] - pose.rotation * (Vec3::Y * body.support_y * body.scale.y);
                candidate.body_poses[index] = Some(pose);
                let center = (body.min + body.max) * 0.5;
                candidate.hit_anchors[index] = pose.transform_point(Vec3::new(
                    center.x,
                    body.min.y + body.reference_height * 0.5,
                    center.z,
                ));
            }
            corners.extend(body.corners(pose));
        }
        candidate.fit_anchored_camera(&corners).then_some(candidate)
    }

    /// A bounded lateral view for an authentic map edge. Only the camera
    /// changes: exact feet, body rotations/scales, and hit anchors stay fixed.
    /// The terrain consumer must independently accept every candidate.
    pub(crate) fn side_camera(
        &self,
        bodies: [Option<BattleBody>; 2],
        clockwise: bool,
    ) -> Option<Self> {
        let mut points = Vec::with_capacity(16);
        for (body, pose) in bodies.into_iter().zip(self.body_poses) {
            points.extend(body?.corners(pose?));
        }
        if points.iter().any(|point| !point.is_finite()) {
            return None;
        }
        let back = self.camera.rotation * Vec3::Z;
        let horizontal = Vec3::new(back.x, 0.0, back.z).try_normalize()?;
        let yaw = if clockwise {
            std::f32::consts::FRAC_PI_2
        } else {
            -std::f32::consts::FRAC_PI_2
        };
        let horizontal = Quat::from_rotation_y(yaw) * horizontal;
        let elevation = 75.0_f32.to_radians();
        let direction = horizontal * elevation.cos() + Vec3::Y * elevation.sin();
        let mut alternative = self.clone();
        alternative.camera = Transform::from_translation(direction).looking_at(Vec3::ZERO, Vec3::Y);
        // Fit anew with the same baseline as the primary camera, rather than
        // inheriting a distance needed only by the other orientation.
        alternative.distance = Self::default().distance;
        alternative
            .fit_anchored_camera(&points)
            .then_some(alternative)
    }

    fn fit_anchored_camera(&mut self, points: &[Vec3]) -> bool {
        self.fit_camera(points);
        let project = self.projector(self.viewport);
        if !self.camera.translation.is_finite()
            || !self.distance.is_finite()
            || !self.far.is_finite()
            || self.hit_anchors.iter().any(|point| !point.is_finite())
            || points.iter().any(|point| {
                let uv = project(*point);
                !uv.is_finite()
                    || uv.x < 0.0899
                    || uv.x > 0.9101
                    || uv.y < self.safe_y.x - 0.0001
                    || uv.y > self.safe_y.y + 0.0001
            })
        {
            return false;
        }
        // Coincident screen-space hit points would collapse the shared source
        // canvas even when the world-space boxes are separate.
        let projection = self.source_projection(self.viewport);
        projection.is_finite() && projection.inverse().is_finite()
    }

    /// Each side of the frustum has the same slope for every vertex. Reduce
    /// the planes to four intercepts once, then solve where opposing planes
    /// intersect. This also works when the HUD leaves an off-centre strip.
    fn fit_asymmetric_portrait(&mut self, points: &[Vec3]) -> bool {
        self.fit_portrait(points, 0.10)
    }

    /// The full motion of both partners and the throws are already in the
    /// hull. Leave a smaller side margin than an idle-only portrait needs.
    pub(crate) fn fit_trainer_formation(&mut self, points: &[Vec3]) {
        if points.is_empty() {
            return;
        }
        let mut candidate = self.clone();
        if candidate.fit_portrait(points, 0.055) {
            *self = candidate;
        } else {
            // A low angle may fail the floor constraint. Keep the trainers
            // in the fit even if the tighter framing cannot be used.
            self.fit_camera(points);
        }
    }

    pub(crate) fn fit_portrait(&mut self, points: &[Vec3], side_margin: f32) -> bool {
        let rotation = self.camera.rotation;
        let view = rotation.inverse();
        let tangent = (CAMERA_FOV * 0.5).tan();
        let h = tangent * (self.viewport.x / self.viewport.y) * (1. - 2. * side_margin);
        let up = tangent * (1. - 2. * (self.safe_y.x + 0.005));
        let down = tangent * (2. * (self.safe_y.y - 0.005) - 1.);
        let left_top = Vec2::new(h, up);
        let right_bottom = Vec2::new(h, down);
        let span = left_top + right_bottom;
        if points.is_empty() || !span.is_finite() || span.min_element() <= 0. {
            return false;
        }
        let mut lo = Vec2::splat(f32::NEG_INFINITY);
        let mut hi = Vec2::splat(f32::INFINITY);
        let mut max_z = f32::NEG_INFINITY;
        let mut min_z = f32::INFINITY;
        for &point in points {
            let p = view * point;
            if !p.is_finite() {
                return false;
            }
            lo = lo.max(p.truncate() + left_top * p.z);
            hi = hi.min(p.truncate() - right_bottom * p.z);
            max_z = max_z.max(p.z);
            min_z = min_z.min(p.z);
        }
        let required = ((lo - hi) / span).max_element().max(max_z + 0.65);
        if !required.is_finite() || required - max_z > 512. {
            return false;
        }
        let depth = required + 0.15;
        let center = ((lo - left_top * depth) + (hi + right_bottom * depth)) * 0.5;
        self.camera.translation = rotation * Vec3::new(center.x, center.y, depth);
        self.distance = depth - (max_z + min_z) * 0.5;
        self.far = (depth - min_z + 30.).max(100.);
        if self.camera.translation.y < FLOOR_Y + 0.65 || !self.camera.translation.is_finite() {
            return false;
        }
        let projection = self.source_projection(self.viewport);
        let project = self.projector(self.viewport);
        projection.is_finite()
            && projection.inverse().is_finite()
            && points.iter().all(|p| {
                let uv = project(*p);
                uv.is_finite()
                    && (side_margin - 0.0001..=1.0001 - side_margin).contains(&uv.x)
                    && (self.safe_y.x..=self.safe_y.y).contains(&uv.y)
            })
    }

    fn fit_camera(&mut self, points: &[Vec3]) {
        let rotation = self.camera.rotation;
        let camera_from_world = rotation.inverse();
        // Center in the fixed camera's axes, then solve every frustum half-plane
        // analytically. A sphere-fit would waste the narrow viewport's width.
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for point in points {
            let p = camera_from_world * *point;
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let target_view = (lo + hi) * 0.5;
        let target = rotation * target_view;
        let tangent = (CAMERA_FOV * 0.5).tan();
        let horizontal = tangent * (self.viewport.x / self.viewport.y) * 0.82;
        // Fit the actual HUD-free strip, including off-center strips on small
        // windows. This moves one camera, never scales either participant.
        let up = tangent * (1.0 - 2.0 * self.safe_y.x);
        let down = tangent * (2.0 * self.safe_y.y - 1.0);
        let vertical = tangent * (self.safe_y.y - self.safe_y.x);
        let shift = tangent * (self.safe_y.x + self.safe_y.y - 1.0);
        let distance = points.iter().fold(self.distance, |distance, point| {
            let p = camera_from_world * (*point - target);
            distance.max(
                (p.z + p.x.abs() / horizontal)
                    .max((p.y + up * p.z) / vertical)
                    .max((-p.y + down * p.z) / vertical)
                    + 0.15,
            )
        });
        self.camera = Transform {
            translation: target + rotation * Vec3::new(0.0, shift * distance, distance),
            rotation,
            ..default()
        };
        self.distance = distance;
        self.far = 100.0_f32.max(distance + (hi - lo).length() + 30.0);
    }
    pub(crate) fn origin(&self, index: usize) -> Vec3 {
        self.origins[index]
    }
    pub(crate) fn visible_y_range(&self) -> Vec2 {
        self.safe_y
    }
    /// The empty stage can precede the first measured HUD by several frames.
    /// Use the live panel edges for a new shot without moving any station or
    /// refitting the established fallback camera.
    pub(crate) fn with_shot_bounds(mut self, bounds: &BattleUiBounds) -> Self {
        let safe = bounds.for_viewport(self.viewport);
        let margin = (safe.y - safe.x) * 0.025;
        self.safe_y = Vec2::new(safe.x + margin, safe.y - margin);
        self
    }
    pub(crate) fn source_position(&self, center: Vec2) -> Vec3 {
        // The bridge publishes displayed LCD coordinates after OAM (8,16).
        let across = (center.x - 40.0) / 84.0;
        let baseline_y = 72.0 - across * 40.0;
        self.hit_anchors[0].lerp(self.hit_anchors[1], across)
            + Vec3::Y * (baseline_y - center.y) * SOURCE_PIXEL_WORLD
    }
    pub(crate) fn source_displacement(&self, offset: Vec2) -> Vec3 {
        let forward = (self.origins[1] - self.origins[0]).normalize();
        forward * offset.x * SOURCE_PIXEL_WORLD + Vec3::Y * offset.y * SOURCE_PIXEL_WORLD
    }
    pub(crate) fn source_pose(&self, center: Vec2, size: Vec2) -> Transform {
        Transform::from_translation(self.source_position(center))
            .with_rotation(self.camera.rotation)
            .with_scale((size * SOURCE_PIXEL_WORLD).extend(1.0))
    }
    /// One camera-facing similarity for the complete source effect canvas.
    /// Fit in physical pixels before normalizing UV: fitting directly in UV
    /// would squash circles on non-square viewports. A single global mapping
    /// preserves seams even when one source picture spans several OAM slots.
    pub(crate) fn source_projection(&self, viewport: Vec2) -> Mat3 {
        let viewport = viewport.max(Vec2::ONE);
        let source_start = Vec2::new(40.0, 72.0);
        let source_delta = Vec2::new(84.0, -40.0);
        let project = self.projector(viewport);
        let start = project(self.hit_anchors[0]) * viewport;
        let end = project(self.hit_anchors[1]) * viewport;
        let target_delta = end - start;
        let denominator = source_delta.length_squared();
        let a = source_delta.dot(target_delta) / denominator;
        let b = source_delta.perp_dot(target_delta) / denominator;
        let dx = Vec2::new(a, b);
        let dy = Vec2::new(-b, a);
        let origin = start - dx * source_start.x - dy * source_start.y;
        // This keeps both original battler anchors exact. Away from those
        // anchors, source paths retain their original shape rather than the
        // former world-plane shear/perspective distortion.
        Mat3::from_cols(
            (dx / viewport).extend(0.0),
            (dy / viewport).extend(0.0),
            (origin / viewport).extend(1.0),
        )
    }
    pub(crate) fn project_point(&self, point: Vec3, viewport: Vec2) -> Vec2 {
        self.projector(viewport)(point)
    }

    /// Snapshot this shot's projection once for a batch of corners or sight samples.
    pub(crate) fn projector(&self, viewport: Vec2) -> impl Fn(Vec3) -> Vec2 + use<> {
        let view = self.camera.to_matrix().inverse();
        let tangent = (CAMERA_FOV * 0.5).tan();
        let aspect = viewport.x / viewport.y;
        move |point| {
            let p = view.transform_point3(point);
            Vec2::new(
                0.5 + p.x / (-p.z * 2.0 * tangent * aspect),
                0.5 - p.y / (-p.z * 2.0 * tangent),
            )
        }
    }
}

#[cfg(test)]
mod framing_tests {
    use super::*;
    fn body(species: &str, meters: f32, min: Vec3, max: Vec3) -> BattleBody {
        BattleBody::modeled(
            species,
            min,
            max,
            model_scale(species, Some(meters), min, max).unwrap(),
        )
    }
    // Without a verified pack these remain the original independent compact
    // sculpt tests. With a pack, use the actual current renderer rig and
    // independently decode its authenticated authored source (studio GLB
    // normally, compact water sculpt for Kettlurk). Never equate different
    // artists' native and portable geometry or feed a compact hull to studio
    // camera constraints.
    fn regional_layout_rig(id: &str, token: &'static str, meters: f32) -> crate::species_rig::SpeciesRig {
        static PACK: std::sync::OnceLock<Option<crystal_assets::CompiledGamePack>> =
            std::sync::OnceLock::new();
        if let Some(pack) = PACK.get_or_init(|| {
            std::env::var_os("CRYSTAL_RENDER_TEST_PACK").map(|path| {
                crystal_assets::read_verified_compiled_game_pack(path)
                    .expect("verified Northstar source pack")
            })
        }) {
            let digits = pack.data().pokedex_entries[id].height_digits;
            assert!(digits > 0 && digits % 100 < 12);
            let native_meters = f32::from(digits / 100 * 12 + digits % 100) * 0.0254;
            assert!(
                (native_meters - meters).abs() < 0.0001,
                "{id}: native Pokédex size"
            );
            let reference = crate::regional_species::tests::pack_authored_fixture(id, token, pack);
            assert!(
                crate::regional_species::prepare_regional_species(id, |key| pack
                    .runtime_files()
                    .get(key)
                    .cloned()),
                "{id}: complete original native bank"
            );
            let actual =
                crate::battle_species_models::rig(id).expect("prepared native authored species");
            assert_eq!(actual.species.name(), token);
            assert_eq!(reference.species.name(), token);
            assert_eq!(actual.studio.is_some(), reference.studio.is_some(), "{id}: authored selector");
            assert_eq!(actual.neutral, reference.neutral, "{id}: exact source mesh");
            assert_eq!(actual.joint_indices, reference.joint_indices, "{id}: authored skin joints");
            assert_eq!(actual.joint_weights, reference.joint_weights, "{id}: authored skin weights");
            assert_eq!(
                actual.neutral_bounds, reference.neutral_bounds,
                "{id}: native model bounds"
            );
            assert_eq!(
                crate::species_rig::motion::battle_bounds(actual),
                crate::species_rig::motion::battle_bounds(&reference),
                "{id}: native motion envelope"
            );
            assert_eq!(
                crate::species_rig::motion::battle_idle_view_boxes(actual),
                crate::species_rig::motion::battle_idle_view_boxes(&reference),
                "{id}: exact current idle hull and individual regions"
            );
            actual.clone()
        } else {
            let local = crate::regional_species::tests::fixture(token);
            assert_eq!(local.species.name(), token);
            local
        }
    }

    fn regional_layout_body(id: &str, token: &'static str, meters: f32) -> BattleBody {
        let rig = regional_layout_rig(id, token, meters);
        let (min, max) = rig.neutral_bounds;
        let mut body = BattleBody::modeled(
            id,
            min,
            max,
            model_scale(id, Some(meters), min, max).unwrap(),
        );
        body.visual_bounds = Some(crate::species_rig::motion::battle_bounds(&rig));
        body.with_source_card_envelope(1.0)
    }

    fn pair() -> [Option<BattleBody>; 2] {
        [
            Some(body(
                "ONIX",
                8.7884,
                Vec3::new(-0.5348557, 0.0, -0.629095),
                Vec3::new(0.5264492, 1.72, 0.3373237),
            )),
            Some(body(
                "DIGLETT",
                0.2032,
                Vec3::new(-0.489595, 0.0, -0.418663),
                Vec3::new(0.489595, 0.82, 0.418663),
            )),
        ]
    }
    /// Heights match the hosted Northstar Pokédex receipts:
    /// Kindlit 1 ft 1 in; Nibbin 8 in. Test original authored neutral and
    /// motion geometry rather than invented boxes or a visual-only scale.
    #[test]
    fn compact_native_early_pair_fills_more_frame_without_changing_size_or_backdrop() {
        let bodies = [
            Some(regional_layout_body("KINDLIT", "kindlit", 0.3302)),
            Some(regional_layout_body("NIBBIN", "nibbin", 0.2032)),
        ];
        let compact = compact_regional_pair(bodies);
        assert!(
            compact > 0.5,
            "actual early partner geometry should qualify: {compact}"
        );
        let viewport = Vec2::new(960., 864.);
        let safe = Vec2::new(0.23, 0.75);
        // Compare the exact prior stage policy with the same body poses,
        // full animation envelopes, source bank and portrait orientation.
        let new = BattleSceneLayout::for_bodies(bodies, viewport).reserve_ui(bodies, safe);
        let baseline =
            BattleSceneLayout::for_free_stage(bodies, viewport, false).reserve_ui(bodies, safe);
        assert_eq!(new.arena_scale, 1.0);
        assert_eq!(baseline.arena_scale, 1.0);
        assert!(
            new.origins[0].distance(new.origins[1])
                < baseline.origins[0].distance(baseline.origins[1])
        );
        assert!(
            new.distance < baseline.distance * 0.92,
            "{} vs {}",
            new.distance,
            baseline.distance
        );
        let screen_height = |layout: &BattleSceneLayout, body: BattleBody, index: usize| {
            let mut neutral = body;
            neutral.visual_bounds = None;
            let pose = layout.body_poses[index].unwrap();
            let (min, max) = neutral.corners(pose).into_iter().fold(
                (f32::INFINITY, f32::NEG_INFINITY),
                |(a, b), p| {
                    let y = layout.project_point(p, viewport).y;
                    (a.min(y), b.max(y))
                },
            );
            max - min
        };
        for (i, body) in bodies.into_iter().enumerate() {
            let body = body.unwrap();
            let pose = new.body_poses[i].unwrap();
            assert_eq!(pose.scale, body.scale);
            assert!(screen_height(&new, body, i) > screen_height(&baseline, body, i) * 1.08);
            for p in body.corners(pose) {
                let uv = new.project_point(p, viewport);
                assert!(
                    (0.0899..=0.9101).contains(&uv.x)
                        && (safe.x - 0.0001..=safe.y + 0.0001).contains(&uv.y)
                );
            }
        }
        let giant = regional_layout_body("KETTLURK", "kettlurk", 2.1336);
        assert_eq!(compact_regional_pair([bodies[0], Some(giant)]), 0.0);
        let mixed = BattleSceneLayout::for_bodies([bodies[0], Some(giant)], viewport);
        assert!(mixed.arena_scale >= 1.0);
        assert_eq!(mixed.body_poses[1].unwrap().scale, giant.scale);
        assert_eq!(
            mixed,
            BattleSceneLayout::for_free_stage([bodies[0], Some(giant)], viewport, false)
        );
    }

    #[test]
    fn extreme_native_presentation_scales_only_small_model_and_tight_idle_hull_keeps_real_vertices()
    {
        use crate::species_rig::{Clip, Playback};
        let viewport = Vec2::new(1024., 576.);
        let safe = Vec2::new(0.267, 0.72);
        let pinit = regional_layout_body("PINIT", "pinit", 0.254);
        let guardian = regional_layout_body("KETTLURK", "kettlurk", 2.1336);
        let pinit_rig = regional_layout_rig("PINIT", "pinit", 0.254);
        let guardian_rig = regional_layout_rig("KETTLURK", "kettlurk", 2.1336);
        let (p_idle, p_boxes) = crate::species_rig::motion::battle_idle_view_boxes(&pinit_rig);
        let (g_idle, g_boxes) = crate::species_rig::motion::battle_idle_view_boxes(&guardian_rig);
        assert!((4..=27).contains(&g_boxes.len()));
        for flipped in [false, true] {
            let original = if flipped {
                [Some(guardian), Some(pinit)]
            } else {
                [Some(pinit), Some(guardian)]
            };
            let small = usize::from(flipped);
            let large = 1 - small;
            let presented = readable_native_stage_pair(original);
            assert_eq!(presented, readable_native_stage_pair(presented));
            assert_eq!(presented[large], original[large]);
            let boosted = presented[small].unwrap();
            assert!(boosted.presentation_boost >= 2.2 && boosted.presentation_boost <= 3.5);
            assert_eq!(boosted.scale, pinit.scale * boosted.presentation_boost);
            assert_eq!(boosted.support_y, pinit.support_y);
            let bank_extent = |b: BattleBody| {
                let (lo, hi) = b.source_bank_bounds.unwrap();
                (hi - lo) * b.scale
            };
            assert!((bank_extent(boosted) - bank_extent(pinit)).length() < 0.0001);
            let original_layout =
                BattleSceneLayout::for_free_stage_with_ui(original, viewport, safe);
            let old_idle = if flipped {
                [g_idle, p_idle]
            } else {
                [p_idle, g_idle]
            };
            let original_close = original_layout
                .native_command_portrait(original, old_idle)
                .unwrap_or(original_layout);
            let stage = BattleSceneLayout::for_free_stage_with_ui(presented, viewport, safe);
            let areas = if flipped {
                [g_boxes.as_slice(), p_boxes.as_slice()]
            } else {
                [p_boxes.as_slice(), g_boxes.as_slice()]
            };
            let shot = stage
                .native_command_portrait_boxes(presented, old_idle, areas)
                .unwrap_or(stage);
            let projected = |layout: &BattleSceneLayout, b: BattleBody, i: usize| {
                let (lo, hi) = neutral_screen_bounds(layout, b, layout.body_poses[i].unwrap());
                (hi - lo).y * viewport.y
            };
            let before = projected(&original_close, pinit, small);
            let after = projected(&shot, boosted, small);
            eprintln!(
                "Native presentation Pinit lane {small} neutral height {before:.1} -> {after:.1}px; boost {:.3}",
                boosted.presentation_boost
            );
            assert!(after >= before * 1.7, "tiny combatant remains illegible");
            for i in 0..2 {
                let b = presented[i].unwrap();
                let p = shot.body_poses[i].unwrap();
                assert_eq!(p.scale, b.scale);
                assert!(
                    (p.transform_point(Vec3::Y * b.support_y) - shot.origins[i]).length() < 0.0001
                );
            }
            let axis = (shot.origins[1] - shot.origins[0]).normalize();
            assert!((shot.body_poses[0].unwrap().rotation * presented[0].unwrap().authored_forward()).dot(axis) > 0.9999);
            assert!((shot.body_poses[1].unwrap().rotation * presented[1].unwrap().authored_forward()).dot(-axis) > 0.9999);
        }
        let pair = [Some(guardian); 2];
        assert_eq!(readable_native_stage_pair(pair), pair);
        let old = BattleSceneLayout::for_free_stage_with_ui(pair, viewport, safe);
        let coarse = old
            .native_command_portrait(pair, [g_idle; 2])
            .unwrap_or_else(|| old.clone());
        let tight = old
            .native_command_portrait_boxes(pair, [g_idle; 2], [&g_boxes, &g_boxes])
            .expect("closer authentic split idle hull");
        assert_eq!(tight.origins, old.origins);
        assert_eq!(tight.body_poses, old.body_poses);
        let heights = |shot: &BattleSceneLayout| {
            shot.body_poses.map(|p| {
                let (lo, hi) = neutral_screen_bounds(shot, guardian, p.unwrap());
                (hi - lo).y * viewport.y
            })
        };
        eprintln!(
            "Native mirror split hull neutral height {:?} -> {:?} pixels",
            heights(&coarse),
            heights(&tight)
        );
        // Test actual weighted vertices between authored key times, not the
        // fictitious extremes of a single whole-model AABB.
        let mut pose = vec![Transform::IDENTITY; guardian_rig.joints.len()];
        let mut skin = vec![Mat4::IDENTITY; pose.len()];
        for i in 0..=24 {
            let t = (i as f32 + 0.37) / 25.;
            guardian_rig
                .sample_into(
                    Clip::Idle,
                    guardian_rig.clip(Clip::Idle).duration * t,
                    Playback::Clamp,
                    &mut pose,
                )
                .unwrap();
            crate::species_rig::motion::battle_float(&guardian_rig, &mut pose);
            guardian_rig.skin_matrices_into(&pose, &mut skin).unwrap();
            for vi in 0..guardian_rig.neutral.positions.len() {
                let point = guardian_rig.skin_point(vi, &skin);
                assert!(
                    g_boxes
                        .iter()
                        .any(|(lo, hi)| point.cmpge(*lo).all() && point.cmple(*hi).all()),
                    "partition underbound at frame {i}"
                );
                for actor in tight.body_poses.iter().flatten() {
                    let uv = tight.project_point(actor.transform_point(point), viewport);
                    assert!((0.0899..=0.9101).contains(&uv.x) && (safe.x..=safe.y).contains(&uv.y));
                }
            }
        }
    }

    /// Actual native four-inch and twelve-inch Pokémon with the 84-inch
    /// guardian, preserving original source artwork and all impact anchors.
    #[test]
    fn native_micro_fighter_retains_physical_bank_and_gains_visible_stage_area() {
        let viewport = Vec2::new(1024., 576.);
        let safe = Vec2::new(0.267, 0.72);
        let guardian = regional_layout_body("KETTLURK", "kettlurk", 2.1336);
        let g_rig = regional_layout_rig("KETTLURK", "kettlurk", 2.1336);
        let (g_idle, g_boxes) = crate::species_rig::motion::battle_idle_view_boxes(&g_rig);
        for (id, token, meters) in [("MIDGEBIT", "midgebit", 0.1016), ("LOOBIT", "loobit", 0.3048)] {
            let small_body = regional_layout_body(id, token, meters);
            let rig = regional_layout_rig(id, token, meters);
            let (s_idle, s_boxes) = crate::species_rig::motion::battle_idle_view_boxes(&rig);
            for small in [0, 1] {
                let large = 1 - small;
                let canonical = if small == 0 { [Some(small_body), Some(guardian)] }
                    else { [Some(guardian), Some(small_body)] };
                let presented = readable_native_stage_pair(canonical);
                let display = presented[small].unwrap();
                assert_eq!(presented[large], canonical[large]);
                assert_eq!(display.scale, small_body.scale * display.presentation_boost);
                assert!(display.presentation_boost > 1. && display.presentation_boost <= 6.5);
                assert_eq!(display.support_y, small_body.support_y);
                let (lo, hi) = display.source_bank_bounds.unwrap();
                let (old_lo, old_hi) = small_body.source_bank_bounds.unwrap();
                assert!(((hi-lo)*display.scale-(old_hi-old_lo)*small_body.scale).length() < 0.0001);
                let original = BattleSceneLayout::for_free_stage_with_ui(canonical, viewport, safe);
                let stage = BattleSceneLayout::for_free_stage_with_ui(presented, viewport, safe);
                let (idle, boxes) = if small == 0 { ([s_idle,g_idle],[s_boxes.as_slice(),g_boxes.as_slice()]) }
                    else { ([g_idle,s_idle],[g_boxes.as_slice(),s_boxes.as_slice()]) };
                let shot = stage.native_command_portrait_boxes(presented, idle, boxes).unwrap_or(stage);
                let pixels = |layout: &BattleSceneLayout, body: BattleBody, index: usize| {
                    let (lo, hi) = neutral_screen_bounds(layout,body,layout.body_poses[index].unwrap());
                    (hi-lo).y*viewport.y
                };
                let before = pixels(&original,small_body,small);
                let after = pixels(&shot,display,small);
                eprintln!("{id} native micro lane={small} physical={meters}m pixels {before:.1}->{after:.1}; emphasis={:.2}",display.presentation_boost);
                assert!(after >= before * 1.65);
                let safe_shot = shot.native_source_safety(presented);
                assert_eq!(safe_shot.hit_anchors,shot.hit_anchors);
                assert_eq!(safe_shot.origins,shot.origins);
                for i in 0..2 {
                    let b = presented[i].unwrap();
                    let pose = safe_shot.body_poses[i].unwrap();
                    assert_eq!(pose.scale,b.scale);
                    assert!((pose.transform_point(Vec3::Y*b.support_y)-safe_shot.origins[i]).length()<0.0001);
                    for p in b.corners(pose) {
                        let uv=safe_shot.project_point(p,viewport);
                        assert!((0.0899..=0.9101).contains(&uv.x) && (safe.x-0.0001..=safe.y+0.0001).contains(&uv.y));
                    }
                }
            }
        }
    }

    #[test]
    fn native_close_command_uses_true_idle_and_guards_displayed_action_geometry() {
        use crate::species_rig::{Clip, Playback};
        let viewport = Vec2::new(1024., 576.);
        let safe = Vec2::new(0.267, 0.72); // a946/a1a actual HUD exclusion
        for (id, token, meters) in [
            ("PINIT", "pinit", 0.254),
            ("BARRICANT", "barricant", 0.762),
            ("KETTLURK", "kettlurk", 2.1336),
        ] {
            let canonical = [
                Some(regional_layout_body(id, token, meters)),
                Some(regional_layout_body("KETTLURK", "kettlurk", 2.1336)),
            ];
            let old = BattleSceneLayout::for_free_stage_with_ui(canonical, viewport, safe);
            let pair = readable_native_stage_pair(canonical);
            let stage = BattleSceneLayout::for_free_stage_with_ui(pair, viewport, safe);
            let rigs = [
                regional_layout_rig(id, token, meters),
                regional_layout_rig("KETTLURK", "kettlurk", 2.1336),
            ];
            let volumes = rigs
                .each_ref()
                .map(crate::species_rig::motion::battle_idle_view_boxes);
            let close = stage
                .native_command_portrait_boxes(
                    pair,
                    [volumes[0].0, volumes[1].0],
                    [&volumes[0].1, &volumes[1].1],
                )
                .unwrap_or_else(|| {
                    panic!("{id}: production native pair has no measurable close command crop")
                });
            let source = close.native_source_safety(pair);
            assert!(!source.has_native_crop());
            assert_eq!(source.origins, close.origins);
            assert_eq!(source.hit_anchors, close.hit_anchors);
            assert_eq!(source.body_poses, close.body_poses);
            let axis = (close.origins[1] - close.origins[0]).normalize();
            let old_axis = (old.origins[1] - old.origins[0]).normalize();
            assert!(axis.dot(old_axis) > 0.9999);
            let mut old_pixels = [0.; 2];
            let mut new_pixels = [0.; 2];
            for i in 0..2 {
                let b = pair[i].unwrap();
                let p = close.body_poses[i].unwrap();
                let o = old.body_poses[i].unwrap();
                assert_eq!(p.scale, b.scale);
                assert_eq!(p.scale, o.scale * b.presentation_boost);
                assert_eq!(p.rotation, o.rotation);
                assert!(
                    (p.transform_point(Vec3::Y * b.support_y) - close.origins[i]).length() < 0.0001
                );
                let a = neutral_screen_bounds(&old, canonical[i].unwrap(), o);
                let c = neutral_screen_bounds(&close, b, p);
                old_pixels[i] = (a.1 - a.0).y * viewport.y;
                new_pixels[i] = (c.1 - c.0).y * viewport.y;
                for p in b.corners(p) {
                    let uv = source.project_point(p, viewport);
                    assert!((0.0899..=0.9101).contains(&uv.x) && (safe.x..=safe.y).contains(&uv.y));
                }
            }
            eprintln!(
                "native {id}/guardian: neutral heights {:?} -> {:?} pixels; depth {:.3} -> {:.3}",
                old_pixels, new_pixels, old.distance, close.distance
            );
            let minimum = if id == "PINIT" { 1.7 } else { 1.08 };
            assert!(
                new_pixels[0] >= old_pixels[0] * minimum,
                "{id} must achieve actual legibility gain"
            );
            assert!(new_pixels[1] >= old_pixels[1] * 0.98);
            if id == "KETTLURK" {
                assert_eq!(close.origins, old.origins);
                assert_eq!(close.body_poses, old.body_poses);
            }
            for clip in [Clip::Idle, Clip::Attack, Clip::Hit] {
                for step in 0..=12 {
                    let mut points = Vec::new();
                    for (i, rig) in rigs.iter().enumerate() {
                        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
                        rig.sample_into(
                            clip,
                            rig.clip(clip).duration * step as f32 / 12.,
                            Playback::Clamp,
                            &mut pose,
                        )
                        .unwrap();
                        crate::species_rig::motion::battle_float(rig, &mut pose);
                        let mut mats = vec![Mat4::IDENTITY; pose.len()];
                        rig.skin_matrices_into(&pose, &mut mats).unwrap();
                        if clip == Clip::Idle {
                            let actor = close.body_poses[i].unwrap();
                            for j in 0..rig.neutral.positions.len() {
                                let uv = close.project_point(
                                    actor.transform_point(rig.skin_point(j, &mats)),
                                    viewport,
                                );
                                assert!(
                                    (0.0899..=0.9101).contains(&uv.x)
                                        && (safe.x..=safe.y).contains(&uv.y),
                                    "{id} actual idle vertex {j} step {step}"
                                );
                            }
                            continue;
                        }
                        let mut body = pair[i].unwrap();
                        let (lo, hi) = crate::species_rig::point_bounds(
                            (0..rig.neutral.positions.len()).map(|j| rig.skin_point(j, &mats)),
                        );
                        body.visual_bounds = Some((lo, hi));
                        points.extend(body.corners(close.body_poses[i].unwrap()));
                    }
                    let fit = close.protect_native_crop(&points);
                    assert_eq!(fit.body_poses, close.body_poses);
                    assert_eq!(fit.hit_anchors, close.hit_anchors);
                    if clip == Clip::Idle {
                        assert_eq!(fit.camera, close.camera);
                    }
                    for p in points {
                        let uv = fit.project_point(p, viewport);
                        assert!(
                            (0.0899..=0.9101).contains(&uv.x) && (safe.x..=safe.y).contains(&uv.y),
                            "{id} {clip:?} step {step} {uv:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn pinit_and_kettlurk_get_real_foreground_depth_without_scale_changes() {
        let pinit = regional_layout_body("PINIT", "pinit", 0.254);
        let guardian = regional_layout_body("KETTLURK", "kettlurk", 2.1336);
        let viewport = Vec2::new(1024., 576.);
        let safe = Vec2::new(0.23, 0.75);
        // Both lineup orders matter: an opponent-side newborn also gets
        // physical foreground depth, without flipping the screen order.
        for pair in [[Some(pinit), Some(guardian)], [Some(guardian), Some(pinit)]] {
            let small = usize::from(pair[1] == Some(pinit));
            let old = BattleSceneLayout::for_bodies(pair, viewport).reserve_ui(pair, safe);
            let new = BattleSceneLayout::for_free_stage_with_ui(pair, viewport, safe);
            let projected_height = |layout: &BattleSceneLayout, index: usize| {
                let mut body = pair[index].unwrap();
                body.visual_bounds = None;
                let pose = layout.body_poses[index].unwrap();
                let (lo, hi) = body
                    .corners(pose)
                    .into_iter()
                    .map(|p| layout.project_point(p, viewport).y)
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), y| {
                        (lo.min(y), hi.max(y))
                    });
                (hi - lo) * viewport.y
            };
            let before = projected_height(&old, small);
            let after = projected_height(&new, small);
            eprintln!(
                "Pinit foreground neutral projected height: {before:.2} -> {after:.2}px; arena {:.2} -> {:.2}",
                old.arena_scale, new.arena_scale
            );
            assert!(after >= before * 1.14, "{before:.2} -> {after:.2}");
            let depth = new
                .origins
                .map(|p| (new.camera.rotation.inverse() * (new.camera.translation - p)).z);
            assert!(depth[small] < depth[1 - small]);
            assert!(new.regional_portrait_arc.is_some());
            let axis = ((new.origins[1] - new.origins[0]) * Vec3::new(1., 0., 1.)).normalize();
            let back = new.camera.rotation * Vec3::Z;
            let yaw = back.dot(axis.cross(Vec3::Y)).atan2(back.dot(-axis));
            let pitch = back.y.asin();
            let same = new.battle_shot(pair, yaw, pitch).unwrap();
            assert!(same.camera.translation.distance(new.camera.translation) < 0.0001);
            for i in 0..=40 {
                let shift = (i as f32 / 40. * std::f32::consts::TAU).sin();
                let shot = new
                    .battle_shot(pair, yaw + shift * 0.2, pitch - shift.abs() * 0.10)
                    .unwrap();
                assert_eq!(shot.body_poses, new.body_poses);
                assert_eq!(shot.hit_anchors, new.hit_anchors);
                for (b, p) in pair.into_iter().zip(shot.body_poses) {
                    for corner in b.unwrap().corners(p.unwrap()) {
                        let uv = shot.project_point(corner, viewport);
                        assert!(
                            (0.0899..=0.9101).contains(&uv.x) && (safe.x..=safe.y).contains(&uv.y)
                        );
                    }
                }
            }
            for (i, body) in pair.iter().flatten().enumerate() {
                let pose = new.body_poses[i].unwrap();
                assert_eq!(pose.scale, body.scale);
                assert_eq!(pose.rotation, old.body_poses[i].unwrap().rotation);
                assert!(
                    pose.transform_point(Vec3::Y * body.support_y)
                        .distance(new.origins[i])
                        < 0.0001
                );
                for p in body.corners(pose) {
                    let uv = new.project_point(p, viewport);
                    assert!((0.0899..=0.9101).contains(&uv.x) && (safe.x..=safe.y).contains(&uv.y));
                }
            }
        }
    }

    #[test]
    fn barricant_and_guardian_moderate_size_contrast_preserves_physical_duel() {
        let small = regional_layout_body("BARRICANT", "barricant", 0.762);
        let guardian = regional_layout_body("KETTLURK", "kettlurk", 2.1336);
        let viewport = Vec2::new(1024., 576.);
        let safe = Vec2::new(0.267, 0.72);
        let pair = [Some(small), Some(guardian)];
        let base = BattleSceneLayout::for_bodies(pair, viewport).reserve_ui(pair, safe);
        let new = BattleSceneLayout::for_free_stage_with_ui(pair, viewport, safe);
        assert_eq!(new.origins, base.origins);
        assert_eq!(new.hit_anchors, base.hit_anchors);
        assert_eq!(new.body_poses, base.body_poses);
        for (index, body) in pair.into_iter().enumerate() {
            let body = body.unwrap();
            let pose = new.body_poses[index].unwrap();
            let before = neutral_screen_bounds(&base, body, pose);
            let after = neutral_screen_bounds(&new, body, pose);
            let old_pixels = (before.1 - before.0) * viewport;
            let new_pixels = (after.1 - after.0) * viewport;
            eprintln!(
                "Barricant/guardian lane {index} {:?} -> {:?} neutral pixels",
                old_pixels, new_pixels
            );
            for p in body.corners(pose) {
                let uv = new.project_point(p, viewport);
                assert!((0.0899..=0.9101).contains(&uv.x) && (safe.x..=safe.y).contains(&uv.y));
            }
        }
    }

    #[test]
    fn equal_native_guardians_get_a_close_opposing_three_quarter_command_and_continuous_action() {
        let guardian = regional_layout_body("KETTLURK", "kettlurk", 2.1336);
        let bodies = [Some(guardian); 2];
        let viewport = Vec2::new(1024., 576.);
        let safe = Vec2::new(0.267, 0.72); // actual a946 1024x576 HUD opening
        let baseline = BattleSceneLayout::for_bodies(bodies, viewport).reserve_ui(bodies, safe);
        let old = baseline.action_dolly(bodies, 0.70);
        let portrait = BattleSceneLayout::for_free_stage_with_ui(bodies, viewport, safe);
        assert!(
            portrait.regional_portrait_arc.is_some(),
            "real authored guardian pair must find a better portrait"
        );
        assert_eq!(
            portrait,
            BattleSceneLayout::for_free_stage_with_ui(bodies, viewport, safe)
        );
        assert_eq!(portrait.origins, baseline.origins);
        assert_eq!(portrait.body_poses, baseline.body_poses);
        assert_eq!(portrait.hit_anchors, baseline.hit_anchors);
        assert_eq!(portrait.arena_scale, baseline.arena_scale);
        let axis = (portrait.origins[1] - portrait.origins[0]).normalize();
        let back = portrait.camera.rotation * Vec3::Z;
        let yaw = back.dot(axis.cross(Vec3::Y)).atan2(back.dot(-axis));
        let elevation = back.y.asin();
        assert!((42.0..=72.01).contains(&yaw.to_degrees()));
        let mut gains = [0.; 2];
        for i in 0..2 {
            let pose = portrait.body_poses[i].unwrap();
            assert!((pose.rotation * guardian.authored_forward()).dot(axis * if i == 0 { 1. } else { -1. }) > 0.9999);
            assert_eq!(pose.scale, guardian.scale);
            assert!(
                pose.transform_point(Vec3::Y * guardian.support_y)
                    .distance(portrait.origins[i])
                    < 0.0001
            );
            let oldb = neutral_screen_bounds(&old, guardian, pose);
            let newb = neutral_screen_bounds(&portrait, guardian, pose);
            let oldwh = oldb.1 - oldb.0;
            let newwh = newb.1 - newb.0;
            gains[i] = newwh.x * newwh.y / (oldwh.x * oldwh.y);
            assert!(gains[i] >= 1.03 && newwh.y >= oldwh.y * 0.87);
            eprintln!(
                "Kettlurk lane {i}: neutral pixels {:.1}x{:.1} -> {:.1}x{:.1}; yaw {:.1} pitch {:.1}",
                oldwh.x * viewport.x,
                oldwh.y * viewport.y,
                newwh.x * viewport.x,
                newwh.y * viewport.y,
                yaw.to_degrees(),
                elevation.to_degrees()
            );
        }
        assert!((gains[0] + gains[1]) * 0.5 >= 1.14);
        let same = portrait.battle_shot(bodies, yaw, elevation).unwrap();
        assert!(
            same.camera
                .translation
                .distance(portrait.camera.translation)
                < 0.001
        );
        assert!(same.camera.rotation.angle_between(portrait.camera.rotation) < 0.0001);
        // Exercise a real source-shaped move angle from command through attack
        // and back. A close command cannot snap to the old wide fit.
        let mut previous = portrait.clone();
        for tick in 0..=80 {
            let t = tick as f32 / 80.;
            let envelope = (std::f32::consts::PI * t).sin().powi(2);
            let shot = portrait
                .battle_shot(
                    bodies,
                    yaw + (2. * t - 1.) * 14_f32.to_radians() * envelope,
                    elevation - 10_f32.to_radians() * envelope,
                )
                .expect("prevalidated orbit");
            assert_eq!(shot.origins, portrait.origins);
            assert_eq!(shot.hit_anchors, portrait.hit_anchors);
            assert_eq!(shot.body_poses, portrait.body_poses);
            for p in bodies
                .into_iter()
                .zip(shot.body_poses)
                .flat_map(|(b, pose)| b.unwrap().corners(pose.unwrap()))
            {
                let uv = shot.project_point(p, viewport);
                assert!(
                    uv.is_finite()
                        && (0.0899..=0.9101).contains(&uv.x)
                        && (safe.x..=safe.y).contains(&uv.y)
                );
            }
            assert!(shot.source_projection(viewport).inverse().is_finite());
            assert!(shot.camera.rotation.angle_between(previous.camera.rotation) < 0.025);
            assert!(
                shot.camera
                    .translation
                    .distance(previous.camera.translation)
                    < portrait.distance * 0.03
            );
            previous = shot;
        }
        assert!(
            previous
                .camera
                .translation
                .distance(portrait.camera.translation)
                < 0.001
        );
    }

    #[test]
    fn kettlurk_real_eye_line_faces_opponent_in_both_single_lane_modes() {
        let rig=regional_layout_rig("KETTLURK", "kettlurk", 2.1336);
        let eye_center=|part:&crate::species_rig::Anatomy| {
            part.vertices.clone().map(|i|Vec3::from_array(rig.neutral.positions[i]))
                .sum::<Vec3>() / part.vertices.len() as f32
        };
        let eyes=rig.anatomy.iter().filter(|p|p.name.contains("/tiny pointed spectral gaze-"))
            .map(eye_center).collect::<Vec<_>>();
        assert_eq!(eyes.len(),2);
        let across=eyes[1]-eyes[0];
        let gaze=Vec3::new(-across.z,0.,across.x).normalize();
        let mask=rig.anatomy.iter().find(|p|p.name.contains("/angular water mask-")).unwrap();
        assert!(((eyes[0]+eyes[1])*0.5-eye_center(mask)).dot(gaze)>0.05);
        let guardian=regional_layout_body("KETTLURK","kettlurk",2.1336);
        assert!(guardian.authored_forward().dot(gaze)>0.999);
        let pinit=regional_layout_body("PINIT","pinit",0.254);
        assert_eq!(pinit.authored_forward(),Vec3::Z);
        let viewport=Vec2::new(1024.,576.);
        for bodies in [[Some(guardian),Some(pinit)],[Some(pinit),Some(guardian)]] {
            for axis in [Vec3::X,Vec3::NEG_X,Vec3::Z,Vec3::NEG_Z] {
                let fixed=BattleSceneLayout::for_anchored_bodies(bodies,[-axis*6.,axis*6.],viewport).unwrap();
                let map=BattleSceneLayout::for_map_bodies(bodies,[-axis*6.,axis*6.],viewport).unwrap();
                let free=BattleSceneLayout::for_bodies(bodies,viewport);
                for baseline in [fixed,map,free] {
                    for layout in [baseline.clone(),baseline.action_dolly(bodies,0.7),
                        baseline.native_source_safety(bodies)] {
                        let toward=((layout.origins[1]-layout.origins[0])*Vec3::new(1.,0.,1.)).normalize();
                        for side in 0..2 {
                            let body=bodies[side].unwrap();
                            let pose=layout.body_poses[side].unwrap();
                            let actual=if body.authored_forward_yaw!=0. {gaze} else {Vec3::Z};
                            assert!((pose.rotation*actual).dot(toward*if side==0 {1.} else {-1.})>0.995);
                            assert_eq!(pose.scale,body.scale);
                            assert!(pose.transform_point(Vec3::Y*body.support_y).distance(layout.origins[side])<0.0001);
                        }
                        assert_eq!(layout.body_poses,baseline.body_poses);
                    }
                }
            }
        }
    }

    #[test]
    fn northstar_modeled_duels_face_across_their_actual_attack_lane() {
        let viewport = Vec2::new(1024., 576.);
        let safe = Vec2::new(0.23, 0.75);
        let small = regional_layout_body("PINIT", "pinit", 0.254);
        let large = regional_layout_body("KETTLURK", "kettlurk", 2.1336);
        for bodies in [[Some(small), Some(large)], [Some(large), Some(small)]] {
            let free = BattleSceneLayout::for_free_stage_with_ui(bodies, viewport, safe);
            let anchored = BattleSceneLayout::for_anchored_bodies(
                bodies,
                [Vec3::new(-5., 0., 0.), Vec3::new(5., 0., 0.)],
                viewport,
            )
            .unwrap();
            let side = anchored.three_quarter_camera(bodies).unwrap();
            for base in [free, anchored, side] {
                assert!(base.readable_facing(bodies).is_none());
                assert_eq!(base.readable_portraits(bodies).unwrap(), base);
                for layout in [base.clone(), base.action_dolly(bodies, 0.70)] {
                    let axis = ((layout.origins[1] - layout.origins[0]) * Vec3::new(1., 0., 1.))
                        .normalize();
                    let a = layout.body_poses[0].unwrap();
                    let b = layout.body_poses[1].unwrap();
                    let front_a = a.rotation * bodies[0].unwrap().authored_forward();
                    let front_b = b.rotation * bodies[1].unwrap().authored_forward();
                    assert!(front_a.dot(axis) > 0.9999);
                    assert!(front_b.dot(-axis) > 0.9999);
                    assert!(front_a.dot(front_b) < -0.9999);
                    assert_eq!(a.scale, bodies[0].unwrap().scale);
                    assert_eq!(b.scale, bodies[1].unwrap().scale);
                    assert_eq!(layout.origins, base.origins);
                    assert_eq!(layout.hit_anchors, base.hit_anchors);
                }
            }
        }
    }

    #[test]
    fn authored_northstar_action_dolly_preserves_contacts_and_uses_real_frustum_headroom() {
        let guardian = regional_layout_body("KETTLURK", "kettlurk", 2.1336);
        let viewport = Vec2::new(1024., 576.);
        let safe = Vec2::new(0.23, 0.72);
        let mut improved = 0;
        for (id, token, meters) in [
            ("PINIT", "pinit", 0.254),
            ("MUSKETUNGE", "musketunge", 2.0828),
            ("VERDIGRIM", "verdigrim", 2.8448),
        ] {
            let subject = regional_layout_body(id, token, meters);
            for bodies in [
                [Some(subject), Some(guardian)],
                [Some(guardian), Some(subject)],
            ] {
                let base = BattleSceneLayout::for_free_stage_with_ui(bodies, viewport, safe);
                // Native free-stage comparison plus a deliberately distant
                // staging camera (same geometry, not a larger Pokémon) which
                // exercises recoverable headroom even if the current command
                // shot is already at its minimum fit.
                for wide in [false, true] {
                    let mut command = base.clone();
                    if wide {
                        command.distance *= 1.65;
                    }
                    let Some(angular) =
                        command.battle_shot(bodies, 90_f32.to_radians(), 24_f32.to_radians())
                    else {
                        continue;
                    };
                    let view = angular.action_dolly(bodies, 0.88);
                    assert_eq!(view.origins, angular.origins);
                    assert_eq!(view.body_poses, angular.body_poses);
                    assert_eq!(view.hit_anchors, angular.hit_anchors);
                    assert_eq!(view.arena_scale, angular.arena_scale);
                    assert_eq!(view.camera.rotation, angular.camera.rotation);
                    assert_eq!(angular.action_dolly(bodies, 0.), angular);
                    assert_eq!(view, angular.action_dolly(bodies, 0.88));
                    for (body, pose) in bodies.into_iter().zip(view.body_poses) {
                        let body = body.unwrap();
                        let pose = pose.unwrap();
                        assert_eq!(body.scale, pose.scale);
                        for point in body.corners(pose) {
                            let uv = view.project_point(point, viewport);
                            assert!(
                                (0.0899..=0.9101).contains(&uv.x)
                                    && (safe.x - 0.0001..=safe.y + 0.0001).contains(&uv.y)
                            );
                        }
                    }
                    if view.camera != angular.camera {
                        assert!(view.distance < angular.distance);
                        improved += 1;
                    }
                    eprintln!(
                        "{id}: {wide} camera distance {:.3} -> {:.3}",
                        angular.distance, view.distance
                    );
                }
            }
        }
        assert!(
            improved > 0,
            "native models have no recoverable dolly headroom"
        );
    }

    #[test]
    fn real_trainer_and_nibbin_use_a_readable_free_stage_without_rescaling() {
        let enemy = regional_layout_body("NIBBIN", "nibbin", 0.2032);
        let look = crate::npc_appearance::look(
            crate::new_bark_actors::character_meshes::CharacterKind::Trainer,
        );
        let mut trainer = BattleBody::modeled(
            "TRAINER",
            Vec3::new(-0.45, 0., -0.45),
            Vec3::new(0.45, look.height, 0.45),
            WORLD_UNITS_PER_METER,
        );
        let r = (0.55 * look.width.max(1.) * look.height).max(0.45);
        trainer.visual_bounds = Some((Vec3::new(-r, 0., -r), Vec3::new(r, look.height * 1.13, r)));
        let bodies = [Some(trainer), Some(enemy)];
        let viewport = Vec2::new(640., 360.);
        let safe = Vec2::new(0.23, 0.75);
        let legacy =
            BattleSceneLayout::for_free_stage(bodies, viewport, false).reserve_ui(bodies, safe);
        let modern = BattleSceneLayout::for_bodies(bodies, viewport).reserve_ui(bodies, safe);
        assert!(compact_regional_pair(bodies) > 0.5);
        assert_eq!(modern.body_poses[1].unwrap().scale, enemy.scale);
        let mut neutral = enemy;
        neutral.visual_bounds = None;
        let height = |layout: &BattleSceneLayout| {
            let (low, high) = neutral
                .corners(layout.body_poses[1].unwrap())
                .into_iter()
                .map(|p| layout.project_point(p, viewport).y)
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), y| {
                    (a.min(y), b.max(y))
                });
            high - low
        };
        assert!(
            height(&modern) > height(&legacy),
            "native projected Nibbin: old={} new={}",
            height(&legacy),
            height(&modern)
        );
        for (body, pose) in bodies.into_iter().zip(modern.body_poses) {
            for p in body.unwrap().corners(pose.unwrap()) {
                let q = modern.project_point(p, viewport);
                assert!(
                    (0.0899..=0.9101).contains(&q.x)
                        && (safe.x - 0.0001..=safe.y + 0.0001).contains(&q.y)
                );
            }
        }
    }

    #[test]
    fn complete_giant_and_tiny_envelopes_fit_one_camera_in_both_aspects() {
        for viewport in [
            Vec2::new(1600.0, 900.0),
            Vec2::new(500.0, 1200.0),
            Vec2::new(1200.0, 500.0),
        ] {
            let bodies = pair();
            let layout = BattleSceneLayout::for_bodies(bodies, viewport);
            for i in 0..2 {
                let body = bodies[i].unwrap();
                let pose = layout.body_poses[i].unwrap();
                assert_eq!(
                    pose.scale, body.scale,
                    "camera fit must never resize a participant"
                );
                for point in body.corners(pose) {
                    let uv = layout.project_point(point, viewport);
                    assert!(
                        uv.x >= 0.085 && uv.x <= 0.915 && uv.y >= 0.225 && uv.y <= 0.755,
                        "{viewport:?} {uv:?}"
                    );
                }
            }
        }
    }
    #[test]
    fn northstar_stage_uses_the_open_space_between_the_panels() {
        let body = BattleBody::modeled(
            "BOREALYNX",
            Vec3::new(-0.5, 0., -0.5),
            Vec3::new(0.5, 1.2, 0.5),
            1.,
        );
        assert!(body.regional);
        let bodies = [Some(body); 2];
        for viewport in [Vec2::new(1440., 790.), Vec2::new(390., 570.)] {
            let safe = Vec2::new(0.24, 0.72);
            let layout = BattleSceneLayout::for_bodies(bodies, viewport).reserve_ui(bodies, safe);
            if viewport.x > viewport.y {
                assert!(layout.distance < BattleSceneLayout::default().distance);
            }
            for pose in layout.body_poses.into_iter().flatten() {
                assert_eq!(pose.scale, body.scale);
                for point in body.corners(pose) {
                    let uv = layout.project_point(point, viewport);
                    assert!((0.089..=0.911).contains(&uv.x) && (safe.x..=safe.y).contains(&uv.y));
                }
            }
        }
    }

    #[test]
    fn actual_hud_strips_fit_whole_bodies_without_changing_scale_or_feet() {
        for viewport in [
            Vec2::new(1280.0, 960.0),
            Vec2::new(640.0, 1136.0),
            Vec2::new(1136.0, 640.0),
        ] {
            let bodies = pair();
            let original = BattleSceneLayout::for_bodies(bodies, viewport);
            for safe in [
                Vec2::new(0.36, 0.64),
                Vec2::new(0.55, 0.88),
                Vec2::new(0.12, 0.43),
            ] {
                let fitted = original.clone().reserve_ui(bodies, safe);
                assert_eq!(fitted.body_poses, original.body_poses);
                assert_eq!(fitted.origins, original.origins);
                assert_eq!(fitted.hit_anchors, original.hit_anchors);
                for i in 0..2 {
                    for point in bodies[i].unwrap().corners(fitted.body_poses[i].unwrap()) {
                        let uv = fitted.project_point(point, viewport);
                        assert!(
                            uv.x >= 0.0899
                                && uv.x <= 0.9101
                                && uv.y >= safe.x - 0.0001
                                && uv.y <= safe.y + 0.0001,
                            "{viewport:?} {safe:?} {uv:?}"
                        );
                    }
                }
                // Resolved alternate terrain cameras must retain the same strip.
                if let Some(alternative) = fitted.side_camera(bodies, true) {
                    assert_eq!(alternative.safe_y, safe);
                }
            }
        }
    }
    #[test]
    fn hud_reservations_do_not_shrink_on_cosmetic_erasure_and_reset_on_resize() {
        let mut bounds = BattleUiBounds::default();
        let view = Vec2::new(1280.0, 960.0);
        bounds.reserve(view, 0.36, 0.64);
        bounds.reserve(view, 0.25, 0.72);
        assert_eq!(bounds.for_viewport(view), Vec2::new(0.36, 0.64));
        bounds.reserve(view, f32::NAN, 0.72);
        assert_eq!(bounds.for_viewport(view), Vec2::new(0.36, 0.64));
        let resized = Vec2::new(2048.0, 1536.0);
        assert_eq!(bounds.for_viewport(resized), Vec2::new(0.23, 0.75));
        bounds.reserve(resized, 0.25, 0.72);
        assert_eq!(bounds.for_viewport(resized), Vec2::new(0.25, 0.72));
    }

    #[test]
    fn source_endpoints_and_midpoints_follow_real_body_anchors() {
        let layout = BattleSceneLayout::for_bodies(pair(), Vec2::new(1200.0, 900.0));
        assert!(
            layout
                .source_position(Vec2::new(40.0, 72.0))
                .distance(layout.hit_anchors[0])
                < 1e-5
        );
        assert!(
            layout
                .source_position(Vec2::new(124.0, 32.0))
                .distance(layout.hit_anchors[1])
                < 1e-5
        );
        assert!(
            layout
                .source_position(Vec2::new(82.0, 52.0))
                .distance(layout.hit_anchors[0].lerp(layout.hit_anchors[1], 0.5))
                < 1e-5
        );
    }
    #[test]
    fn switching_size_or_viewport_changes_layout_but_repeating_does_not() {
        let original = BattleSceneLayout::for_bodies(pair(), Vec2::new(1600.0, 900.0));
        assert_eq!(
            original,
            BattleSceneLayout::for_bodies(pair(), Vec2::new(1600.0, 900.0))
        );
        assert_ne!(
            original,
            BattleSceneLayout::for_bodies(pair(), Vec2::new(500.0, 1200.0))
        );
        let mut switched = pair();
        switched.swap(0, 1);
        assert_ne!(
            original,
            BattleSceneLayout::for_bodies(switched, Vec2::new(1600.0, 900.0))
        );
    }
}

#[cfg(test)]
mod source_registration_tests {
    use super::*;
    #[test]
    fn similarity_matches_fitted_anchors_and_source_shapes_in_both_directions() {
        let min = Vec3::new(-0.5348557, 0.0, -0.629095);
        let max = Vec3::new(0.5264492, 1.72, 0.3373237);
        let onix = BattleBody::modeled(
            "ONIX",
            min,
            max,
            model_scale("ONIX", Some(8.7884), min, max).unwrap(),
        );
        let min = Vec3::new(-0.489595, 0.0, -0.418663);
        let max = Vec3::new(0.489595, 0.82, 0.418663);
        let diglett = BattleBody::modeled(
            "DIGLETT",
            min,
            max,
            model_scale("DIGLETT", Some(0.2032), min, max).unwrap(),
        );
        for bodies in [[Some(onix), Some(diglett)], [Some(diglett), Some(onix)]] {
            for viewport in [Vec2::new(1600.0, 900.0), Vec2::new(500.0, 1200.0)] {
                let layout = BattleSceneLayout::for_bodies(bodies, viewport);
                let projection = layout.source_projection(viewport);
                let start = Vec2::new(40.0, 72.0);
                let end = Vec2::new(124.0, 32.0);
                let map = |pixel: Vec2| {
                    let h = projection * pixel.extend(1.0);
                    h.truncate() / h.z
                };
                assert!(
                    (map(start) - layout.project_point(layout.hit_anchors[0], viewport)).length()
                        < 0.00001
                );
                assert!(
                    (map(end) - layout.project_point(layout.hit_anchors[1], viewport)).length()
                        < 0.00001
                );
                for source in [
                    Vec2::ZERO,
                    Vec2::new(48.0, 88.0),
                    Vec2::new(90.0, 68.0),
                    Vec2::new(132.0, 48.0),
                    Vec2::new(160.0, 95.0),
                ] {
                    let homogeneous = projection * source.extend(1.0);
                    let projected = homogeneous.truncate() / homogeneous.z;
                    let dx = (map(source + Vec2::X * 8.0) - projected) * viewport;
                    let dy = (map(source + Vec2::Y * 8.0) - projected) * viewport;
                    assert!((dx.length() / dy.length() - 1.0).abs() < 0.00005);
                    assert!(dx.normalize().dot(dy.normalize()).abs() < 0.00005);
                    let inverse = projection.inverse() * projected.extend(1.0);
                    assert!((inverse.truncate() / inverse.z).abs_diff_eq(source, 0.005));
                }
            }
        }
    }
    #[test]
    fn cyndaquil_hit_anchor_is_on_body_below_flame_height() {
        let min = Vec3::new(-0.327255, 0.0, -0.536956);
        let max = Vec3::new(0.327255, 1.25, 0.536956);
        let body = BattleBody::modeled(
            "CYNDAQUIL",
            min,
            max,
            model_scale("CYNDAQUIL", Some(0.508), min, max).unwrap(),
        );
        let layout = BattleSceneLayout::for_bodies(
            [Some(body), Some(BattleBody::source_card(1.0))],
            Vec2::new(1600.0, 900.0),
        );
        let pose = layout.body_poses[0].unwrap();
        let local = pose
            .to_matrix()
            .inverse()
            .transform_point3(layout.hit_anchors[0]);
        assert!((local.y - 0.716729 * 0.5).abs() < 1e-5);
        assert!(local.y < 0.716729 && local.y > 0.0);
    }
}

#[cfg(test)]
mod anchored_layout_tests {
    use super::*;

    fn route36_pair() -> [Option<BattleBody>; 2] {
        [
            ("CYNDAQUIL", 0.508, Vec3::new(0.65451, 1.25, 1.073912)),
            ("SUDOWOODO", 1.1938, Vec3::new(0.770198, 0.82, 0.226966)),
        ]
        .map(|(species, meters, extent)| {
            // A nonzero local floor proves that grounding uses neutral bounds,
            // independently of authored root height and animation envelopes.
            let min = Vec3::new(-extent.x * 0.5, -0.125, -extent.z * 0.5);
            let max = min + extent;
            Some(BattleBody::modeled(
                species,
                min,
                max,
                model_scale(species, Some(meters), min, max).unwrap(),
            ))
        })
    }

    fn anchors() -> [Vec3; 2] {
        // One adjacent core tile is four battle units after the map root scale.
        [Vec3::new(28.0, 1.5, 44.0), Vec3::new(28.0, 1.5, 40.0)]
    }

    fn assert_close(actual: Vec3, expected: Vec3) {
        assert!(
            actual.abs_diff_eq(expected, 0.00001),
            "{actual:?} != {expected:?}"
        );
    }

    #[test]
    fn unown_letter_plane_opens_without_changing_opponent_pose_size_or_support() {
        for side in 0..2 {
            let mut bodies = route36_pair();
            bodies[side] = Some(BattleBody::modeled(
                "UNOWN",
                Vec3::new(-0.4, 0., -0.06),
                Vec3::new(0.4, 1., 0.06),
                1.,
            ));
            for axis in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                let viewport = Vec2::new(800., 600.);
                let base = BattleSceneLayout::for_anchored_bodies(
                    bodies,
                    [-axis * 4., axis * 4.],
                    viewport,
                )
                .unwrap()
                .battle_shot(bodies, 90.0_f32.to_radians(), 24.0_f32.to_radians())
                .unwrap();
                let readable = base.readable_portraits(bodies).unwrap();
                assert_eq!(readable.origins, base.origins);
                assert_eq!(readable.body_poses[1 - side], base.body_poses[1 - side]);
                let pose = readable.body_poses[side].unwrap();
                let opponent = axis * if side == 0 { 1. } else { -1. };
                let viewer = ((base.camera.translation - base.origins[side])
                    * Vec3::new(1., 0., 1.))
                .normalize();
                assert!((pose.rotation * Vec3::Z).dot(opponent) > 0.70);
                assert!((pose.rotation * Vec3::Z).dot(viewer).abs() > 0.60);
                assert_eq!(pose.scale, base.body_poses[side].unwrap().scale);
                assert!(
                    (pose.transform_point(Vec3::Y * bodies[side].unwrap().support_y)
                        - base.origins[side])
                        .length()
                        < 0.00001
                );
                for point in bodies[side].unwrap().corners(pose) {
                    let uv = readable.project_point(point, viewport);
                    assert!(uv.x >= 0.0899 && uv.x <= 0.9101 && uv.y >= 0.2299 && uv.y <= 0.7501);
                }
            }
        }
    }

    #[test]
    fn early_support_check_uses_the_same_boxes_and_keeps_the_camera_fit() {
        let bodies = route36_pair();
        let anchors = [Vec3::NEG_X * 4., Vec3::X * 4.];
        let viewport = Vec2::new(800., 600.);
        let safe = Vec2::new(0.23, 0.75);
        let baseline = BattleSceneLayout::for_map_bodies(bodies, anchors, viewport)
            .expect("separated bodies")
            .reserve_ui(bodies, safe);
        let checked = BattleSceneLayout::for_supported_map_bodies(
            bodies, anchors, viewport, safe,
            |points| Some(*points) == baseline.pair_corners(bodies),
        ).expect("same support points");
        assert_eq!(checked.camera, baseline.camera);
        assert_eq!(checked.distance, baseline.distance);
        assert_eq!(checked.hit_anchors, baseline.hit_anchors);
        assert!(BattleSceneLayout::for_supported_map_bodies(
            bodies, anchors, viewport, safe, |_| false,
        ).is_none());
    }

    #[test]
    fn readable_facing_keeps_opponents_feet_sizes_and_original_effect_registration() {
        let bodies = route36_pair();
        let viewport = Vec2::new(800.0, 600.0);
        for axis in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let base =
                BattleSceneLayout::for_anchored_bodies(bodies, [-axis * 4.0, axis * 4.0], viewport)
                    .unwrap()
                    .battle_shot(bodies, 90.0_f32.to_radians(), 24.0_f32.to_radians())
                    .unwrap();
            let readable = base.readable_facing(bodies).unwrap();
            assert_eq!(readable.origins, base.origins);
            for index in 0..2 {
                let body = bodies[index].unwrap();
                let pose = readable.body_poses[index].unwrap();
                let opponent = axis * if index == 0 { 1.0 } else { -1.0 };
                assert!((pose.rotation * Vec3::Z).dot(opponent) > 0.83);
                let viewer = ((base.camera.translation - base.origins[index])
                    * Vec3::new(1.0, 0.0, 1.0))
                .normalize();
                assert!(
                    (pose.rotation * Vec3::Z).dot(viewer)
                        > (base.body_poses[index].unwrap().rotation * Vec3::Z).dot(viewer),
                    "the face must become more visible while retaining the opponent-facing hemisphere"
                );
                assert_eq!(pose.scale, base.body_poses[index].unwrap().scale);
                assert!(
                    (pose.transform_point(Vec3::Y * body.support_y) - base.origins[index]).length()
                        < 0.00001
                );
                for point in body.corners(pose) {
                    let uv = readable.project_point(point, viewport);
                    assert!(uv.x >= 0.0899 && uv.x <= 0.9101 && uv.y >= 0.2299 && uv.y <= 0.7501);
                }
            }
            let projection = readable.source_projection(viewport);
            for (index, source) in [Vec2::new(40., 72.), Vec2::new(124., 32.)]
                .into_iter()
                .enumerate()
            {
                let projected = (projection * source.extend(1.0)).truncate();
                assert!(
                    (projected - readable.project_point(readable.hit_anchors[index], viewport))
                        .length()
                        < 0.00001
                );
            }
        }
    }

    #[test]
    fn encounter_camera_follows_each_source_corridor_without_moving_the_pair() {
        for axis in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let anchors = [-axis * 2.0, axis * 2.0];
            let layout = BattleSceneLayout::for_anchored_bodies(
                route36_pair(),
                anchors,
                Vec2::new(800.0, 600.0),
            )
            .unwrap();
            let forward = *layout.camera.forward();
            let ground_direction = Vec3::new(forward.x, 0.0, forward.z).normalize();
            assert!(ground_direction.dot(axis) > 0.985);
            assert_eq!(layout.origins, anchors);
            assert_eq!(layout.arena_scale, 1.0);
        }
    }

    #[test]
    fn alternate_camera_keeps_body_contact_scale_and_one_source_similarity() {
        let mut bodies = route36_pair();
        for body in bodies.iter_mut().flatten() {
            body.visual_bounds = Some((body.min - Vec3::splat(0.10), body.max + Vec3::splat(0.20)));
        }
        for axis in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            for viewport in [Vec2::new(800.0, 600.0), Vec2::new(600.0, 1200.0)] {
                let original = BattleSceneLayout::for_anchored_bodies(
                    bodies,
                    [-axis * 4.0, axis * 4.0],
                    viewport,
                )
                .unwrap();
                for clockwise in [false, true] {
                    let opposite = original.side_camera(bodies, clockwise).unwrap();
                    assert_eq!(opposite.origins, original.origins);
                    assert_eq!(opposite.body_poses, original.body_poses);
                    assert_eq!(opposite.hit_anchors, original.hit_anchors);
                    assert_eq!(opposite.arena_scale, 1.0);
                    assert_eq!(opposite, original.side_camera(bodies, clockwise).unwrap());
                    assert!(
                        Vec3::new(
                            opposite.camera.forward().x,
                            0.0,
                            opposite.camera.forward().z
                        )
                        .normalize()
                        .dot(axis)
                        .abs()
                            < 0.13
                    );
                    for (body, pose) in bodies.into_iter().zip(opposite.body_poses) {
                        for point in body.unwrap().corners(pose.unwrap()) {
                            let uv = opposite.project_point(point, viewport);
                            assert!(
                                uv.x >= 0.0899
                                    && uv.x <= 0.9101
                                    && uv.y >= 0.2299
                                    && uv.y <= 0.7501
                            );
                        }
                    }
                    let mapping = opposite.source_projection(viewport);
                    let start = mapping * Vec3::new(40.0, 72.0, 1.0);
                    let end = mapping * Vec3::new(124.0, 32.0, 1.0);
                    assert!(start.truncate().abs_diff_eq(
                        opposite.project_point(opposite.hit_anchors[0], viewport),
                        0.00001
                    ));
                    assert!(end.truncate().abs_diff_eq(
                        opposite.project_point(opposite.hit_anchors[1], viewport),
                        0.00001
                    ));
                    let dx = (mapping * Vec3::X).truncate() * viewport;
                    let dy = (mapping * Vec3::Y).truncate() * viewport;
                    assert!((dx.length() - dy.length()).abs() < 0.00001);
                    assert!(dx.dot(dy).abs() < 0.00001);
                }
            }
        }
    }

    #[test]
    fn three_quarter_view_keeps_support_scale_and_source_canvas_in_each_corridor() {
        let mut bodies = route36_pair();
        for body in bodies.iter_mut().flatten() {
            body.visual_bounds = Some((body.min - Vec3::splat(0.10), body.max + Vec3::splat(0.20)));
        }
        for axis in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            for viewport in [Vec2::new(800.0, 600.0), Vec2::new(600.0, 1200.0)] {
                let original = BattleSceneLayout::for_anchored_bodies(
                    bodies,
                    [-axis * 4.0, axis * 4.0],
                    viewport,
                )
                .unwrap();
                let camera = original.three_quarter_camera(bodies).unwrap();
                assert_eq!(camera.origins, original.origins);
                assert_eq!(camera.body_poses, original.body_poses);
                assert_eq!(camera.hit_anchors, original.hit_anchors);
                assert_eq!(camera.arena_scale, original.arena_scale);
                assert_eq!(camera, original.three_quarter_camera(bodies).unwrap());
                let back = camera.camera.rotation * Vec3::Z;
                assert!((back.y.asin().to_degrees() - 35.0).abs() < 0.0001);
                let player = camera.project_point(camera.hit_anchors[0], viewport);
                let enemy = camera.project_point(camera.hit_anchors[1], viewport);
                assert!(
                    player.x < enemy.x,
                    "the pair must retain readable left/right staging"
                );
                for (body, pose) in bodies.into_iter().zip(camera.body_poses) {
                    for point in body.unwrap().corners(pose.unwrap()) {
                        let uv = camera.project_point(point, viewport);
                        assert!(
                            uv.x >= 0.0899 && uv.x <= 0.9101 && uv.y >= 0.2299 && uv.y <= 0.7501
                        );
                    }
                }
                let mapping = camera.source_projection(viewport);
                assert!(
                    (mapping * Vec3::new(40.0, 72.0, 1.0))
                        .truncate()
                        .abs_diff_eq(player, 0.00001)
                );
                assert!(
                    (mapping * Vec3::new(124.0, 32.0, 1.0))
                        .truncate()
                        .abs_diff_eq(enemy, 0.00001)
                );
                let dx = (mapping * Vec3::X).truncate() * viewport;
                let dy = (mapping * Vec3::Y).truncate() * viewport;
                assert!((dx.length() - dy.length()).abs() < 0.00001);
                assert!(dx.dot(dy).abs() < 0.00001);
            }
        }
    }

    #[test]
    fn route36_fixed_anchors_keep_neutral_feet_scale_and_corridor_facing() {
        let bodies = route36_pair();
        let anchors = anchors();
        let layout =
            BattleSceneLayout::for_anchored_bodies(bodies, anchors, Vec2::new(1600.0, 900.0))
                .unwrap();
        assert_eq!(layout.origins, anchors);
        assert_eq!(layout.arena_scale, 1.0);
        assert_eq!(layout.origins[0].distance(layout.origins[1]), 4.0);
        for i in 0..2 {
            let body = bodies[i].unwrap();
            let pose = layout.body_poses[i].unwrap();
            assert_eq!(pose.scale, body.scale);
            assert_close(pose.transform_point(Vec3::Y * body.min.y), anchors[i]);
            assert_close(
                pose.rotation * Vec3::Z,
                Vec3::Z * if i == 0 { -1.0 } else { 1.0 },
            );
            let center = (body.min + body.max) * 0.5;
            assert_close(
                layout.hit_anchors[i],
                pose.transform_point(Vec3::new(
                    center.x,
                    body.min.y + body.reference_height * 0.5,
                    center.z,
                )),
            );
            let meters = [0.508, 1.1938][i];
            assert!(
                (body.reference_height * pose.scale.y / WORLD_UNITS_PER_METER - meters).abs()
                    < 0.00001
            );
        }
        let player = bodies[0].unwrap();
        let target = bodies[1].unwrap();
        assert!(
            (target.reference_height * target.scale.y / (player.reference_height * player.scale.y)
                - 2.35)
                .abs()
                < 0.00001
        );
    }

    #[test]
    fn animated_corners_fit_hud_margins_without_regrounding_or_camera_motion() {
        let neutral = route36_pair();
        let animated = neutral.map(|body| {
            let mut body = body.unwrap();
            body.visual_bounds = Some((
                body.min - Vec3::new(0.05, 0.15, 0.10),
                body.max + Vec3::new(0.10, 0.35, 0.10),
            ));
            Some(body)
        });
        let mut elevated = anchors();
        elevated[0].y = 2.5;
        elevated[1].y = 3.25;
        let mut rotation = None;
        for anchors in [anchors(), elevated] {
            for viewport in [
                Vec2::new(1600.0, 900.0),
                Vec2::new(500.0, 1200.0),
                Vec2::new(1200.0, 500.0),
                Vec2::new(300.0, 1600.0),
            ] {
                let before =
                    BattleSceneLayout::for_anchored_bodies(neutral, anchors, viewport).unwrap();
                let layout =
                    BattleSceneLayout::for_anchored_bodies(animated, anchors, viewport).unwrap();
                assert_eq!(layout.origins, anchors);
                assert_eq!(layout.body_poses, before.body_poses);
                assert_eq!(layout.hit_anchors, before.hit_anchors);
                assert_eq!(
                    layout,
                    BattleSceneLayout::for_anchored_bodies(animated, anchors, viewport).unwrap()
                );
                if let Some(rotation) = rotation {
                    assert_eq!(layout.camera.rotation, rotation);
                }
                rotation = Some(layout.camera.rotation);
                for i in 0..2 {
                    let body = animated[i].unwrap();
                    let pose = layout.body_poses[i].unwrap();
                    assert_close(pose.transform_point(Vec3::Y * body.min.y), anchors[i]);
                    let corners = body.corners(pose);
                    assert!(corners.iter().any(|point| point.y < anchors[i].y));
                    for point in corners {
                        let uv = layout.project_point(point, viewport);
                        let view =
                            layout.camera.rotation.inverse() * (point - layout.camera.translation);
                        assert!(view.z < 0.0 && -view.z < layout.far);
                        assert!(
                            uv.x >= 0.0899 && uv.x <= 0.9101 && uv.y >= 0.2299 && uv.y <= 0.7501,
                            "{anchors:?} {viewport:?} {uv:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn fixed_separation_rejects_neutral_and_animated_intersections() {
        let bodies = route36_pair();
        let viewport = Vec2::new(1600.0, 900.0);
        let near = [Vec3::ZERO, Vec3::new(0.0, 0.0, -0.5)];
        assert!(BattleSceneLayout::for_anchored_bodies(bodies, near, viewport).is_none());
        let giant = bodies.map(|body| {
            body.map(|mut body| {
                body.scale *= 4.0;
                body
            })
        });
        assert!(BattleSceneLayout::for_anchored_bodies(giant, anchors(), viewport).is_none());
        let mut animated = bodies;
        let body = animated[0].as_mut().unwrap();
        body.visual_bounds = Some((body.min - Vec3::Z * 3.0, body.max + Vec3::Z * 3.0));
        assert!(BattleSceneLayout::for_anchored_bodies(animated, anchors(), viewport).is_none());
        assert!(BattleSceneLayout::for_anchored_bodies(bodies, anchors(), viewport).is_some());
        // The generic arena retains its existing automatic widening behavior.
        let generic = BattleSceneLayout::for_bodies(giant, viewport);
        assert!(generic.arena_scale > 1.0);
        for i in 0..2 {
            assert_eq!(
                generic.body_poses[i].unwrap().scale,
                giant[i].unwrap().scale
            );
        }
    }

    #[test]
    fn invalid_inputs_cannot_enable_an_anchored_scene() {
        let bodies = route36_pair();
        let viewport = Vec2::new(1600.0, 900.0);
        let fit = |bodies, anchors, viewport| {
            BattleSceneLayout::for_anchored_bodies(bodies, anchors, viewport)
        };
        for pair in [
            [None, bodies[1]],
            [bodies[0], None],
            [Some(BattleBody::source_card(1.0)), bodies[1]],
        ] {
            assert!(fit(pair, anchors(), viewport).is_none());
        }
        for invalid in [
            Vec2::ZERO,
            Vec2::new(-1.0, 900.0),
            Vec2::new(f32::NAN, 900.0),
            Vec2::new(1600.0, f32::INFINITY),
        ] {
            assert!(fit(bodies, anchors(), invalid).is_none());
        }
        for invalid in [
            [Vec3::ZERO; 2],
            [Vec3::ZERO, Vec3::Y],
            [Vec3::splat(f32::NAN), Vec3::ZERO],
            [Vec3::ZERO, Vec3::splat(f32::INFINITY)],
        ] {
            assert!(fit(bodies, invalid, viewport).is_none());
        }
        let base = bodies[0].unwrap();
        let mut invalid_bodies = Vec::new();
        for scale in [
            Vec3::ZERO,
            Vec3::new(-1.0, 1.0, 1.0),
            Vec3::splat(f32::NAN),
            Vec3::splat(f32::INFINITY),
        ] {
            invalid_bodies.push(BattleBody { scale, ..base });
        }
        for reference_height in [0.0, -1.0, f32::NAN, f32::INFINITY, 100.0] {
            invalid_bodies.push(BattleBody {
                reference_height,
                ..base
            });
        }
        for support_y in [
            f32::NAN,
            f32::INFINITY,
            base.min.y - 0.01,
            base.max.y + 0.01,
        ] {
            invalid_bodies.push(BattleBody { support_y, ..base });
        }
        invalid_bodies.extend([
            BattleBody {
                min: base.max,
                ..base
            },
            BattleBody {
                max: base.min - Vec3::ONE,
                ..base
            },
            BattleBody {
                min: Vec3::splat(f32::NAN),
                ..base
            },
            BattleBody {
                max: Vec3::splat(f32::INFINITY),
                ..base
            },
            BattleBody {
                visual_bounds: Some((base.max, base.min)),
                ..base
            },
            BattleBody {
                visual_bounds: Some((Vec3::splat(f32::NAN), base.max)),
                ..base
            },
            BattleBody {
                visual_bounds: Some((base.min + Vec3::splat(0.01), base.max)),
                ..base
            },
        ]);
        for body in invalid_bodies {
            assert!(
                fit([Some(body), bodies[1]], anchors(), viewport).is_none(),
                "{body:?}"
            );
        }
    }

    #[test]
    fn anchored_source_mapping_keeps_hits_round_shapes_and_shared_tile_edges() {
        let mut anchors = anchors();
        anchors[1].y += 0.75;
        for (bodies, anchors) in [
            (route36_pair(), anchors),
            (
                [route36_pair()[1], route36_pair()[0]],
                [anchors[1], anchors[0]],
            ),
        ] {
            for viewport in [Vec2::new(1600.0, 900.0), Vec2::new(500.0, 1200.0)] {
                let layout =
                    BattleSceneLayout::for_anchored_bodies(bodies, anchors, viewport).unwrap();
                let projection = layout.source_projection(viewport);
                let map = |source: Vec2| {
                    let point = projection * source.extend(1.0);
                    point.truncate() / point.z
                };
                for (i, source) in [Vec2::new(40.0, 72.0), Vec2::new(124.0, 32.0)]
                    .into_iter()
                    .enumerate()
                {
                    assert_close(layout.source_position(source), layout.hit_anchors[i]);
                    assert!(map(source).abs_diff_eq(
                        layout.project_point(layout.hit_anchors[i], viewport),
                        0.00001
                    ));
                    let pose = layout.source_pose(source, Vec2::splat(8.0));
                    assert_eq!(pose.rotation, layout.camera.rotation);
                    assert_close(pose.translation, layout.hit_anchors[i]);
                }
                assert_close(
                    layout.source_position(Vec2::new(82.0, 52.0)),
                    layout.hit_anchors[0].lerp(layout.hit_anchors[1], 0.5),
                );
                assert_close(
                    layout.source_displacement(Vec2::new(8.0, 3.0)),
                    (anchors[1] - anchors[0]).normalize() * 8.0 * SOURCE_PIXEL_WORLD
                        + Vec3::Y * 3.0 * SOURCE_PIXEL_WORLD,
                );
                for source in [
                    Vec2::ZERO,
                    Vec2::new(48.0, 88.0),
                    Vec2::new(90.0, 68.0),
                    Vec2::new(160.0, 95.0),
                ] {
                    let dx = (map(source + Vec2::X * 8.0) - map(source)) * viewport;
                    let dy = (map(source + Vec2::Y * 8.0) - map(source)) * viewport;
                    assert!((dx.length() / dy.length() - 1.0).abs() < 0.00005);
                    assert!(dx.normalize().dot(dy.normalize()).abs() < 0.00005);
                    let inverse = projection.inverse() * map(source).extend(1.0);
                    assert!((inverse.truncate() / inverse.z).abs_diff_eq(source, 0.005));
                    // Reconstruct both sides of neighboring OAM tiles using
                    // their centers and the same global effect-canvas basis.
                    let left_edge = map(source + Vec2::splat(4.0)) * viewport + dx * 0.5;
                    let right_edge = map(source + Vec2::new(12.0, 4.0)) * viewport - dx * 0.5;
                    let top_edge = map(source + Vec2::splat(4.0)) * viewport + dy * 0.5;
                    let bottom_edge = map(source + Vec2::new(4.0, 12.0)) * viewport - dy * 0.5;
                    assert!(left_edge.abs_diff_eq(right_edge, 0.0005));
                    assert!(top_edge.abs_diff_eq(bottom_edge, 0.0005));
                }
            }
        }
    }
}

#[cfg(test)]
mod diglett_capsule_reference_tests {
    use super::*;
    #[test]
    fn diglett_scale_and_projection_measure_the_stored_capsule_without_soil() {
        let rig = crate::species_rig::rig(crate::species_rig::Species::Diglett);
        let capsule = rig
            .anatomy
            .iter()
            .find(|part| part.name.starts_with("Body /"))
            .unwrap();
        let ys: Vec<_> = capsule
            .vertices
            .clone()
            .map(|i| rig.neutral.positions[i][1])
            .collect();
        let span = ys.iter().copied().fold(f32::NEG_INFINITY, f32::max)
            - ys.iter().copied().fold(f32::INFINITY, f32::min);
        let (min, max) = rig.neutral_bounds;
        assert!(span < max.y - min.y);
        assert!((reference_span("DIGLETT", min, max) - span).abs() < 0.000001);
        let scale = model_scale("DIGLETT", Some(0.2032), min, max).unwrap();
        let body = BattleBody::modeled("DIGLETT", min, max, scale);
        assert!((body.reference_height - span).abs() < 0.000001);
        assert!((span * scale / WORLD_UNITS_PER_METER - 0.2032).abs() < 0.000001);
    }
}

#[cfg(test)]
mod mantine_reference_tests {
    use super::*;
    #[test]
    fn mantine_pack_dimension_measures_its_longitudinal_ray_body() {
        let rig = crate::species_rig::rig(crate::species_rig::Species::Mantine);
        let (min, max) = rig.neutral_bounds;
        let span = reference_span("MANTINE", min, max);
        assert_eq!(span, (max - min).z);
        assert!(span > (max - min).y * 2.0);
        let pack_dimension = 2.1082;
        let scale = model_scale("MANTINE", Some(pack_dimension), min, max).unwrap();
        assert!((span * scale / WORLD_UNITS_PER_METER - pack_dimension).abs() < 0.000001);
        let body = BattleBody::modeled("MANTINE", min, max, scale);
        assert_eq!(body.scale, Vec3::splat(scale));
        assert_eq!(body.reference_height, (max - min).y);
        assert_eq!(body.support_y, min.y);
    }
}
