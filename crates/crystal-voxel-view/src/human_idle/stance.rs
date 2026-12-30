//! Field silhouettes. Open space at the elbows and turn the shoulder
//! line against the planted legs. Story props supply a few specific rests.

use bevy::math::{Quat, Vec3, vec3};
use crystal_render_api::northstar_cast::{Design, Mark};

use super::arm_reach::Target;
use crate::new_bark_actors::trainer_motion::Gesture;
use crate::open_people::PersonRig;

#[derive(Clone, Copy, Default)]
pub(super) struct Stance {
    pub(super) turn: f32,
    /// Preferred support leg. Positive loads the character's left foot.
    pub(super) support: f32,
    pub(super) strap: Option<usize>,
    pub(super) open: [f32; 2],
    pub(super) hands: [Option<Target>; 2],
}

/// Establish the field stance once. Both targets then stay fixed through
/// glances, breathing and conversation. Only the pivot can lift a foot.
pub(super) fn plant(source: &str, support: f32, units: f32, feet: &mut [(Vec3, Quat); 2]) {
    let (width, step, toe) = match source {
        // Keep the back shoe under the weight and let the light knee
        // turn out, slightly ahead of the other. The walk inherits both.
        "mn_player_m" => (-0.010, -0.068, [-0.074, 0.187]),
        "mn_player_f" => (-0.018, 0.026, [0.155, -0.050]),
        "mn_rival_reed" => (0.041, -0.057, [0.135, 0.039]),
        "mn_prof_tamarack" => (0.009, -0.045, [0.046, 0.022]),
        "mn_resident_mom" => (-0.012, 0.025, [0.18, 0.026]),
        "mn_resident_youngster" => (0.007, -0.076, [0.033, 0.192]),
        "mn_resident_nurse" | "mn_local_night_nurse" | "mn_resident_receptionist" => {
            (-0.016, 0.009, [0.041, 0.022])
        }
        "mn_resident_scientist" | "mn_portrait_scientist" => (0.011, 0.016, [0.019, 0.10]),
        "mn_story_jo" => (-0.031, 0.048, [0.180, 0.012]),
        "mn_resident_teacher" => (-0.022, 0.009, [0.107, -0.013]),
        "mn_north_bell_captain" => (0.022, -0.039, [0.007, 0.104]),
        "mn_portrait_ice_enforcer" => (0.058, -0.017, [0.093, 0.075]),
        _ => {
            let s = support.signum();
            (-0.004, -0.018 - 0.046 * support, [0.070 - 0.096 * s, 0.070 + 0.096 * s])
        }
    };
    for (side, (p, rotation)) in feet.iter_mut().enumerate() {
        let sign = if side == 0 { 1. } else { -1. };
        // The bind ankle already sits well behind the hip. Keep the
        // supporting shoe near the hip instead of pushing both knees out.
        *p += vec3(width * sign, 0., step * sign + 0.023 * support.abs()) * units;
        *rotation = Quat::from_rotation_y(sign * toe[side]) * *rotation;
    }
}

impl Stance {
    /// Keep the character's physical commitments when looking around or
    /// talking. A free hand can signal while the other carries the prop.
    pub(super) fn direct(self, gesture: &mut Gesture, quiet: f32, hold: f32) {
        if hold <= 0. {
            return;
        }
        if let Some(side) = self.strap {
            // A glance at an occupied hand becomes a check of the buckle.
            // Use the hand already holding it, whichever way the head turns.
            let pull = gesture.adjust[side].max(gesture.adjust[1 - side]);
            let check = gesture.signal[side] * quiet;
            gesture.nod -= 0.14 * check;
            gesture.signal[side] -= check;
            for (reach, adjust) in gesture.reach.iter_mut().zip(gesture.adjust) {
                *reach = (*reach - adjust).max(0.);
            }
            gesture.adjust = [0.; 2];
            gesture.adjust[side] = pull.max(check);
        }
        let mut occupied = self.hands.map(|hand| hand.is_some());
        if let Some(side) = self.strap {
            occupied[side] = true;
        }
        match occupied {
            [false, false] => {}
            [true, true] => {
                // With folded arms, let a conversational accent read in
                // the shoulders and chin without pulling the wrists apart.
                let emphasis = gesture.signal[0].max(gesture.signal[1]) * hold;
                gesture.shoulder += 0.090 * emphasis * self.support;
                gesture.nod += 0.045 * emphasis;
            }
            _ => {
                let side = usize::from(occupied[1]);
                let accent = gesture.signal[side] * hold;
                gesture.signal[side] -= accent;
                gesture.signal[1 - side] = gesture.signal[1 - side].max(accent);
            }
        }
    }

    pub(super) fn new(rig: &PersonRig, design: &Design, elbow: [f32; 2], lean: f32) -> Self {
        let hip = rig.hips_joint;
        let chest = rig.chest_joint;
        match design.semantic_source() {
            "mn_player_m" => Self {
                turn: -0.181,
                support: 1.,
                strap: Some(1),
                open: [0.040, 0.084],
                ..Self::default()
            },
            "mn_player_f" => Self {
                turn: 0.132,
                support: -0.92,
                strap: Some(0),
                open: [0.085, 0.024],
                ..Self::default()
            },
            "mn_rival_reed" => Self {
                turn: -0.206,
                support: 0.96,
                open: [0., 0.041],
                hands: [Some(Target::on(hip, vec3(0.473, 1.512, 0.227), -0.51, 0.26)), None],
                ..Self::default()
            },
            "mn_resident_mom" => Self {
                turn: 0.183,
                support: -0.84,
                open: [0.022, 0.],
                hands: [None, Some(Target::on(hip, vec3(-0.253, 1.602, 0.363), -0.52, 0.21))],
                ..Self::default()
            },
            "mn_resident_youngster" => Self {
                turn: -0.221,
                support: 0.75,
                strap: Some(1),
                open: [0.038, 0.094],
                ..Self::default()
            },
            "mn_story_jo" => Self {
                // One hand on the lapel, the other supporting the elbow.
                turn: 0.205,
                support: -0.88,
                hands: [
                    Some(Target::on(chest, vec3(0.113, 2.055, 0.387), -0.28, 0.44)),
                    Some(Target::on(chest, vec3(0.309, 1.779, 0.474), -0.33, 0.40)),
                ],
                ..Self::default()
            },
            "mn_resident_gentleman" => Self {
                turn: -0.187,
                support: 0.84,
                open: [0.023, 0.],
                hands: [None, Some(Target::on(chest, vec3(-0.141, 2.013, 0.410), -0.26, 0.46))],
                ..Self::default()
            },
            "mn_resident_teacher" => Self {
                turn: 0.171,
                support: -0.72,
                hands: [
                    Some(Target::on(hip, vec3(-0.142, 1.590, 0.495), -0.57, 0.41)),
                    Some(Target::on(hip, vec3(-0.030, 1.518, 0.422), -0.26, 0.25)),
                ],
                ..Self::default()
            },
            "mn_north_bell_captain" => Self {
                // Keep the row of buttons visible. The hands meet behind
                // the belt, so the elbows frame the coat in front view.
                turn: -0.124,
                support: 0.69,
                hands: [
                    Some(Target::on(hip, vec3(-0.027, 1.518, -0.369), 0.33, 0.22)),
                    Some(Target::on(hip, vec3(0.033, 1.559, -0.468), 0.41, 0.36)),
                ],
                ..Self::default()
            },
            "mn_portrait_ice_enforcer" => Self {
                turn: -0.154,
                support: 0.55,
                hands: [
                    Some(Target::on(chest, vec3(-0.341, 2.016, 0.587), -0.68, 0.47)),
                    Some(Target::on(chest, vec3(0.343, 1.766, 0.550), -0.67, 0.43)),
                ],
                ..Self::default()
            },
            "mn_prof_tamarack" => Self {
                turn: 0.147,
                support: 0.77,
                open: [0.055, 0.],
                // The field notebook is sewn onto the chest, above the bag.
                hands: [None, Some(Target::on(chest, vec3(-0.183, 1.919, 0.515), -0.32, 0.53))],
                ..Self::default()
            },
            "mn_resident_scientist" | "mn_portrait_scientist" => Self {
                turn: -0.169,
                support: -0.73,
                open: [0.047, 0.],
                hands: [None, Some(Target::on(chest, vec3(0.13, 1.802, 0.459), -0.56, 0.39))],
                ..Self::default()
            },
            "mn_resident_nurse" | "mn_local_night_nurse" | "mn_resident_receptionist" => Self {
                turn: 0.104,
                support: -0.59,
                hands: [
                    Some(Target::on(hip, vec3(0.031, 1.476, 0.422), -0.33, 0.13)),
                    Some(Target::on(hip, vec3(-0.051, 1.539, 0.505), -0.36, 0.23)),
                ],
                ..Self::default()
            },
            _ if matches!(design.mark, Mark::Bag | Mark::Satchel | Mark::Case) => Self {
                // Keep the free hand out of the bag. The other hand
                // gathers the diagonal strap just below the collar.
                turn: -0.177,
                support: 0.79,
                open: [0.099, 0.],
                hands: [None, Some(Target::on(chest, vec3(-0.088, 2.064, 0.453), -0.35, 0.59))],
                ..Self::default()
            },
            _ => {
                // Carry the existing profession-specific elbow and weight
                // preference through to the whole outline on other outfits.
                let bias = (elbow[0] - elbow[1] + 2.4 * lean).clamp(-0.19, 0.19);
                let support = if bias.abs() < 0.005 {
                    0.63
                } else {
                    (0.54 + 1.34 * bias.abs()).copysign(bias)
                };
                Self {
                    turn: -0.159 * support,
                    support,
                    open: [0.048 - 0.04 * support, 0.048 + 0.04 * support],
                    ..Self::default()
                }
            }
        }
    }
}
