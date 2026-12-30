//! Field silhouettes. Open space at the elbows and turn the shoulder
//! line against the planted legs. Story props supply a few specific rests.

use bevy::math::{Quat, Vec3, vec3};

use super::arm_reach::Target;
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

fn role(source: &str) -> &str {
    source.split_once("_wardrobe_").map_or(source, |(role, _)| role)
}

/// Establish the field stance once. Both targets then stay fixed through
/// glances, breathing and conversation. Only the pivot can lift a foot.
pub(super) fn plant(source: &str, support: f32, units: f32, feet: &mut [(Vec3, Quat); 2]) {
    let (width, step, toe) = match role(source) {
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
    pub(super) fn new(rig: &PersonRig, source: &str, elbow: [f32; 2], lean: f32) -> Self {
        let hip = rig.hips_joint;
        let chest = rig.chest_joint;
        match role(source) {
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
