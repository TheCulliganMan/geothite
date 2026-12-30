//! Skinning is continuous across the edge of a sleeve, kneecap or boot.
use super::super::designs::Hat;
use super::super::detail::Layer;
use super::super::surface::DIGITS;
use super::{
    Cut, Design, Figure, GOLD, HIPS, INK, Mark, PlayerBottoms, Quat, Ring, SHOULDERS, Vec3, WHITE,
    shade, v,
};

// The outside of the elbow stretches and the inside stacks into a
// diagonal fold. A second, softer gather sits just above the wrist band.
// Each fold dies out before the far side so the sleeve never looks ribbed.
fn sleeve_fold(row: usize, side: f32, front: f32) -> (f32, f32) {
    let inner = (0.38 + 0.62 * front).max(0.);
    let outer = (-front).max(0.);
    let diagonal = (0.57 + 0.43 * side).powi(2);
    let cuff = (0.76 - 0.24 * front) * (0.68 + 0.32 * side);
    let (volume, tone) = match row {
        2 => (0.035, 0.11),
        4 => (-0.052 * diagonal, -0.12 * diagonal),
        5 => (0.096 * inner, 0.11 * inner),
        6 => (-0.105 * inner * diagonal, -0.29 * inner * diagonal),
        7 => (0.10 * outer - 0.075 * inner, -0.20 * inner),
        8 => (0.07 * inner * diagonal, 0.12 * inner * diagonal),
        9 => (0.04 * inner, 0.08 * inner),
        10 => (-0.066 * diagonal, -0.165 * diagonal),
        11 => (0.04 * cuff, 0.02 * cuff),
        12 => (0.122 * cuff, 0.13 * cuff),
        13 => (-0.054 * cuff, -0.22 * cuff),
        _ => (0., 0.),
    };
    (1. + volume, 1. + tone)
}

pub(super) fn sleeve(m: &mut Figure, d: &Design, s: f32, arm: u16) {
    let voss = d.source == "mn_portrait_ice_enforcer";
    // Preserve Voss's existing continuous arm geometry/weights, but bind
    // its entire surface to the approved olive coat (not exposed skin).
    let bare = d.cut == Cut::Race
        || matches!(d.mark, Mark::Armor | Mark::Cuffs | Mark::Juggle)
        || d.source == "mn_timekeeper";
    let puff = matches!(d.cut, Cut::Skirt | Cut::Dress) || d.mark == Mark::Whistle;
    let rolled = d.cut == Cut::Work || matches!(d.mark, Mark::Rescue | Mark::Map | Mark::Spark);
    let short = bare
        || puff
        || rolled
        || matches!(d.cut, Cut::Shirt | Cut::Shorts | Cut::Jersey)
        || (d.cut == Cut::Vest && d.source != "mn_trail_photographer");
    let brawn = d.width >= 1.08 || d.mark == Mark::Cuffs;
    let lavender = d.source == "mn_portrait_pokefan_m_wardrobe_max";
    let color = if lavender {
        d.trim // lavender shirt under the denim overalls
    } else if bare && !voss {
        d.skin
    } else if d.cut == Cut::Vest && matches!(d.mark, Mark::Whistle | Mark::Beard | Mark::Pack) {
        d.trim
    } else {
        d.top
    };
    let r = if brawn {
        0.193
    } else if bare {
        0.124
    } else if puff {
        0.169
    } else {
        0.154
    };
    let r = r * if brawn {
        0.975
    } else if d.female {
        0.876
    } else {
        0.924
    };
    let shoulder = v(0.336 * s, 2.359, 0.017);
    let elbow = v(0.805 * s, 2.317, 0.004);
    let wrist = v(1.329 * s, 2.276, 0.04);
    let rot = Quat::from_rotation_arc(Vec3::Y, (wrist - shoulder).normalize());
    let upper = |t: f32, rad: f32| {
        Ring::at(arm, shoulder.lerp(elbow, t), rad, rad * 0.993).blend(
            if t < 0.5 { SHOULDERS } else { arm + 1 },
            if t < 0.5 {
                (0.49 - t * 1.61).max(0.)
            } else {
                ((t - 0.75) * 2.).max(0.)
            },
        )
    };
    let lower = |t: f32, rad: f32| {
        Ring::at(arm + 1, elbow.lerp(wrist, t), rad, rad * 0.96).blend(
            if t < 0.5 { arm } else { arm + 2 },
            if t < 0.5 {
                (0.5 - t * 1.8).max(0.)
            } else {
                ((t - 0.815) * 1.44).max(0.)
            },
        )
    };
    let shape = if puff {
        [0.68, 1.06, 1.244, 1.32, 1.235, 0.96, 0.87, 0.755]
    } else if bare {
        [0.61, 0.954, 1.094, 0.978, 1.032, 0.921, 0.793, 0.736]
    } else if rolled {
        [0.66, 1., 1.13, 1.051, 1.12, 1.185, 0.915, 0.837]
    } else {
        [0.66, 1.003, 1.114, 1.066, 0.991, 1.04, 0.958, 0.908]
    };
    let mut j = 0;
    let rings = [-0.17, 0.049, 0.23, 0.415, 0.614, 0.781, 0.914, 1.].map(|t| {
        let q = upper(t, r * shape[j]);
        j += 1;
        q
    });
    let size = if short {
        if brawn {
            0.144
        } else if d.female {
            0.096
        } else {
            0.106
        }
    } else {
        r * 0.961
    };
    let robe = d.cut == Cut::Robe;
    let flare = if robe {
        2.04
    } else if d.cut == Cut::Gi {
        1.3
    } else if short {
        0.727
    } else {
        0.88
    };
    let start = if bare { r * 0.736 } else { r * 0.831 };
    let armshape = [
        (-0.036, start),
        (0.032, start * 1.046),
        (0.17, size * 1.115),
        (0.291, size * 1.071),
        (0.54, size * (0.524 + flare * 0.53)),
        (0.781, size * (0.29 + flare * 0.789)),
        (0.91, size * flare),
        (1., size * if short { 0.704 } else { 0.826 }),
    ];
    let forearm = armshape.map(|(t, w)| lower(t, w));
    let mut continuous = [rings[7]; 15];
    let skin = if short && !bare {
        m.loft(color, rot, 14, 0.95, &rings);
        &forearm[..]
    } else {
        // Keep a single row of shared normals and skin weights at the elbow.
        continuous[..8].copy_from_slice(&rings);
        continuous[8..].copy_from_slice(&forearm[1..]);
        if bare && !voss && !lavender {
            &continuous[..]
        } else {
            // Stack the last gather above the cuff. The next section is
            // already inside the trim at its upper edge, even on the
            // outside of the fold when the wrist turns in a backswing.
            if !short {
                continuous[12] = lower(0.67, size * (0.30 + 0.79 * flare));
                continuous[13] = lower(0.76, size * 0.91 * flare);
            }
            m.shaped_loft(color, rot, 18, 0.95, &continuous, |row, [x, z]| {
                sleeve_fold(row, s * x, z)
            });
            &[]
        }
    };
    if !bare {
        let trim = if puff || rolled || d.cut == Cut::Jacket {
            shade(color, 0.895)
        } else {
            d.trim
        };
        if short {
            let cuff = if puff {
                r * 1.02
            } else if rolled {
                r * 1.16
            } else {
                r * 0.999
            };
            let edge = if puff { 0.788 } else { 0.725 };
            m.loft(
                trim,
                rot,
                14,
                0.93,
                &[
                    upper(edge - 0.04, cuff * 0.92),
                    upper(edge, cuff),
                    upper(0.919, cuff * 0.99),
                    upper(0.953, cuff * 0.918),
                ],
            );
            m.loft(
                shade(color, 1.08),
                rot,
                14,
                0.93,
                &[
                    upper(0.885, cuff * 1.01),
                    upper(0.918, cuff * 1.015),
                    upper(0.949, cuff * 0.965),
                ],
            );
        } else {
            let cuff = size * flare * 1.076;
            m.loft(
                trim,
                rot,
                18,
                0.95,
                &[
                    lower(0.747, cuff * 0.91),
                    lower(0.763, cuff * 1.01),
                    lower(0.782, cuff * 1.027),
                    lower(0.938, cuff),
                    lower(0.961, cuff * 0.896),
                ],
            );
            m.loft(
                if robe || matches!(d.mark, Mark::Cape | Mark::Beard) {
                    d.accent
                } else {
                    shade(trim, 1.14)
                },
                rot,
                18,
                0.95,
                &[lower(0.807, cuff * 1.042), lower(0.851, cuff * 1.039)],
            );
            if !voss && matches!(d.cut, Cut::Track | Cut::Jacket | Cut::Police | Cut::Peacoat) {
                let edge = if matches!(d.cut, Cut::Police | Cut::Peacoat) {
                    d.accent
                } else {
                    d.trim
                };
                let p = shoulder.lerp(elbow, 0.39) + v(0., r * 0.933, r * 0.387);
                m.turned(
                    arm,
                    edge,
                    p,
                    v(0.136, 0.045, 0.062),
                    Quat::from_rotation_z(-0.097 * s),
                );
                m.oval(
                    arm,
                    d.accent,
                    p + v(0., 0.018, 0.029),
                    v(0.057, 0.042, 0.04),
                );
            }
        }
    }
    if voss {
        // Tailored dark-green wrist cuff uses the same native arm skin
        // and bends with the forearm rather than an unweighted prop.
        let w = size * 1.067;
        m.loft(d.trim,rot,12,0.937,&[
            lower(0.80,w*0.86),lower(0.83,w),lower(0.94,w*0.95),lower(0.96,w*0.81),
        ]);
    }
    if !voss && matches!(
        d.mark,
        Mark::Armor
            | Mark::Cuffs
            | Mark::Wrap
            | Mark::Watch
            | Mark::Sport
            | Mark::Mittens
            | Mark::Spark
    ) {
        let band = if d.mark == Mark::Wrap { WHITE } else { INK };
        let w = size * 1.067;
        m.loft(
            band,
            rot,
            12,
            0.937,
            &[
                lower(0.502, w * 0.84),
                lower(0.532, w),
                lower(0.876, w * 0.947),
                lower(0.903, w * 0.81),
            ],
        );
        for f in [0.58, 0.79] {
            m.loft(
                d.accent,
                rot,
                12,
                0.94,
                &[lower(f, w * 1.015), lower(f + 0.056, w * 1.017)],
            );
        }
        if d.mark == Mark::Watch {
            let p = elbow.lerp(wrist, 0.689) + v(0., 0.06, w * 0.883);
            m.oval(arm + 1, d.accent, p, v(0.086, 0.086, 0.04));
            m.oval(arm + 1, WHITE, p + v(0., 0., 0.026), v(0.064, 0.068, 0.022));
        }
    }
    if d.mark == Mark::Armor {
        m.oval(
            arm,
            INK,
            shoulder + v(0.086 * s, 0.065, 0.),
            v(0.248, 0.177, 0.246),
        );
        m.oval(
            arm,
            d.trim,
            shoulder + v(0.096 * s, 0.098, 0.),
            v(0.227, 0.174, 0.245),
        );
        for x in [0.01, 0.137] {
            m.oval(
                arm,
                d.boots,
                shoulder + v(x * s, 0.122, 0.228),
                v(0.034, 0.034, 0.029),
            );
        }
    }
    hand(m, d, s, arm + 2, wrist, rot, skin);
}

// Four separately tapered digits curl toward the palm. The thumb is
// opposed on the front edge so that the same hand reads in a wave.
fn hand(m: &mut Figure, d: &Design, s: f32, j: u16, wrist: Vec3, q: Quat, skin: &[Ring]) {
    let voss = d.source == "mn_portrait_ice_enforcer";
    let cut = !voss && (matches!(d.mark, Mark::Spark | Mark::Sport | Mark::Cuffs | Mark::Sash)
        || d.hat == Hat::Cycle);
    let leather = voss || d.mark == Mark::Scarf || d.mark == Mark::Cage && s < 0.;
    let (glove, palm_layer) = if leather {
        (d.boots, Layer::Leather)
    } else if cut || matches!(d.mark, Mark::Lamp | Mark::Mittens) {
        (INK, Layer::Cloth)
    } else {
        (d.skin, Layer::Skin)
    };
    let k = if d.width > 1.08 {
        0.995
    } else if d.female {
        0.772
    } else {
        0.874
    };
    // Supinate an open hand around the forearm itself. The thumb
    // travels above the palm, and the heel stays on the wrist joint.
    let spread = s > 0. && matches!(d.mark, Mark::Whistle | Mark::Scarf | Mark::Spark)
        || s < 0. && d.mark == Mark::Rescue;
    let angle = if spread {
        -1.33
    } else if d.mark == Mark::Monarch {
        -0.714
    } else {
        0.
    };
    let roll = Quat::from_axis_angle(v(1., -0.092 * s, 0.).normalize(), angle);
    let joined = !skin.is_empty() && palm_layer == Layer::Skin && angle == 0.;
    if !skin.is_empty() && !joined {
        let first = m.positions.len();
        m.loft(d.skin, q, 14, 0.96, skin);
        m.finish(first, Layer::Skin);
    }
    let q = roll * q;
    let at = |x: f32, y: f32, z: f32| wrist + roll * v(x * s, y - 0.092 * x, z) * k;
    let [knuckle, tip, opposition] = DIGITS[usize::from(s < 0.)];
    // Supinated gestures fan the fingers across a different axis. Preserve
    // that open palm and the single padded surface of a mitten.
    let grip = if angle == 0. && d.mark != Mark::Mittens {
        1.
    } else {
        0.
    };
    let palm = [
        (-0.036, 0.0, 0.082, 0.074, 0.),
        (0.017, 0.0, 0.089, 0.092, 0.),
        (0.084, 0.005, 0.098, 0.132, 0.04),
        (0.148, -0.006, 0.084, 0.14, 0.30),
        (0.2, -0.019, 0.054, 0.129, 0.78),
    ]
    .map(|(x, y, w, h, bend)| {
        Ring::at(j, at(x, y, -0.007), w * k, h * k).blend(knuckle, bend * grip)
    });
    let first = m.positions.len();
    if joined {
        // A continuous forearm, wrist and palm share the crease normals.
        // Two capped lofts used to leave a dark bracelet on bare arms.
        let mut rings = [palm[0]; 19];
        rings[..skin.len()].copy_from_slice(skin);
        rings[skin.len()..skin.len() + 4].copy_from_slice(&palm[1..]);
        m.loft(glove, q, 14, 0.94, &rings[..skin.len() + 4]);
    } else {
        m.loft(glove, q, 12, 0.84, &palm);
    }
    if cut {
        m.finish(first, palm_layer);
    }
    if d.mark == Mark::Mittens {
        m.turned(
            j,
            glove,
            at(0.223, -0.037, -0.019),
            v(0.118, 0.095, 0.155),
            q,
        );
    } else {
        for (f, len) in [0.094, 0.133, 0.153, 0.14].into_iter().enumerate() {
            let z = f as f32 * 0.064 - 0.102;
            let r = if f == 0 { 0.032 } else { 0.036 };
            let rings = [
                (0.002, 0.0, 1.),
                (0.321, -0.002, 1.055),
                (0.746, -0.019, 0.962),
                (0.934, -0.043, 0.793),
                (1., -0.063, 0.364),
            ]
            .map(|(t, y, scl)| {
                // Use the actual distance from the wrist. The shorter
                // digits stop before the second bend of the shared chain.
                // The supplied hand shares one bend chain. Shape a relaxed
                // knuckle arc underneath it. The little finger folds in
                // first and the index stays a little clearer of the palm.
                let curl = [0.245, 0.146, 0.061, -0.057][f] * grip;
                let group = [0.014, 0.007, 0.004, 0.016][f] * grip;
                let sweep = curl * len * t * t;
                let x = 0.16 + len * t * if spread { 1.353 } else { 1. } - 0.38 * sweep;
                let bone = if x * k > 0.251 { tip } else { knuckle };
                Ring::at(
                    j,
                    at(
                        x,
                        -0.012 + y * if spread { 0.16 } else { 0.68 } - sweep,
                        z * (1. + t * if spread { 0.965 } else { 0.056 }) + group * t,
                    ),
                    r * k * scl * 1.194,
                    r * k * scl,
                )
                .blend(bone, grip * (0.41 + (1.13 + curl) * t).min(1.))
            });
            let finger = m.positions.len();
            m.loft(if cut { d.skin } else { glove }, q, 9, 0.94, &rings);
            if cut {
                m.finish(finger, Layer::Skin);
                m.oval(j, glove, at(0.171, 0.005, z), v(0.06, 0.054, 0.036));
            }
        }
    }
    let thumb = [
        (0.029, -0.008, 0.053, 0.038),
        (0.078, -0.039, 0.102, 0.064),
        (0.134, -0.064, 0.148, 0.054),
        (0.191, -0.089, 0.16, 0.042),
        (0.212, -0.105, 0.152, 0.021),
    ];
    let thumb_start = m.positions.len();
    m.loft(
        if cut { d.skin } else { glove },
        q,
        10,
        0.95,
        &thumb.map(|(x, y, z, r)| {
            Ring::at(
                j,
                at(x, y, z + if spread { 0.42 * (z - 0.053) } else { 0. }),
                r * k,
                r * k,
            )
            .blend(opposition, grip * ((x - 0.029) * 7.).clamp(0., 1.))
        }),
    );
    if cut {
        m.finish(thumb_start, Layer::Skin);
    } else {
        m.finish(first, palm_layer);
    }
}

pub(super) fn trousers(
    m: &mut Figure,
    d: &Design,
    s: f32,
    leg: u16,
    bottoms: Option<PlayerBottoms>,
    waistband: Option<f32>,
) {
    let photographer = d.source == "mn_trail_photographer";
    let short = photographer
        || matches!(bottoms, Some(PlayerBottoms::Shorts | PlayerBottoms::Skirt))
        || matches!(d.cut, Cut::Shorts | Cut::Skirt | Cut::Race | Cut::Dress)
        || matches!(d.mark, Mark::Whistle | Mark::Net | Mark::Basket)
        || matches!(
            d.source,
            "mn_portrait_camper"
                | "mn_portrait_schoolboy"
                | "mn_timekeeper"
                | "mn_portrait_cooltrainer_f"
                | "mn_city_cyclist_m"
                | "mn_city_cyclist_f"
        );
    let sandal = d.mark == Mark::Rescue;
    let bare = matches!(d.cut, Cut::Gi | Cut::Race);
    let cargo = bottoms == Some(PlayerBottoms::Cargo)
        || matches!(d.cut, Cut::Work | Cut::Police)
        || matches!(
            d.mark,
            Mark::Armor | Mark::Scarf | Mark::Tackle | Mark::Lamp | Mark::Map
        );
    let boot = matches!(
        d.cut,
        Cut::Work | Cut::Formal | Cut::Peacoat | Cut::Coat | Cut::Tunic | Cut::Police | Cut::Robe
    ) || matches!(
        d.mark,
        Mark::Tackle | Mark::Scarf | Mark::Armor | Mark::Whistle | Mark::Mittens | Mark::Monarch
    ) || photographer;
    let full =
        cargo || d.width > 1.08 || matches!(d.cut, Cut::Gi | Cut::Jacket) || d.mark == Mark::Spark;
    let hip = v(0.202 * s, 1.301, 0.031);
    let knee = v(0.274 * s, 0.78, 0.011);
    let ankle = v(0.303 * s, 0.193, -0.149);
    let radius = if full {
        0.218
    } else if d.female {
        0.158
    } else {
        0.18
    };
    let up = |t: f32, r: f32| {
        let depth = r * 1.123;
        let mut center = knee.lerp(hip, t);
        // Tuck the fronts of the upper legs under the continuous hip panel.
        // Taper the side seams to meet the jacket without moving the knee.
        let (width, inset) = if let Some(limit) = waistband {
            let excess = (center.x.abs() + r - limit).max(0.);
            let width = r - excess * ((t - 0.75) / 0.28).clamp(0., 1.);
            let inset = 0.5 * (depth - 0.182).max(0.) * ((t - 0.36) / 0.38).clamp(0., 1.);
            (width, inset)
        } else {
            (r, 0.)
        };
        center.z -= inset;
        Ring::at(leg, center, width, depth - inset).blend(
            if t > 0.56 { HIPS } else { leg + 1 },
            if t > 0.56 {
                ((t - 0.744) * 1.617).clamp(0., 0.805)
            } else {
                (0.49 - t * 2.).max(0.)
            },
        )
    };
    let low = |t: f32, r: f32| {
        Ring::at(leg + 1, ankle.lerp(knee, t), r, r * 1.069).blend(
            if t > 0.5 { leg } else { leg + 2 },
            if t > 0.5 {
                ((t - 0.759) * 2.).max(0.)
            } else {
                (0.5 - t * 2.2).max(0.)
            },
        )
    };
    let tights = matches!(d.mark, Mark::Monarch | Mark::Ski);
    let sock = if tights {
        INK
    } else if short {
        d.skin
    } else {
        d.bottom
    };
    let skirt = bottoms == Some(PlayerBottoms::Skirt) || matches!(d.cut, Cut::Skirt | Cut::Dress);
    let hem = if d.mark == Mark::Whistle {
        0.291
    } else if skirt {
        0.521
    } else {
        0.153
    };
    let slim = short || sandal;
    let calf = if slim {
        if d.female { 0.119 } else { 0.129 }
    } else if full {
        0.199
    } else {
        0.16
    };
    // Use one continuous surface across the knee. Two capped lofts gave
    // the same joint two sets of normals and an overlap when it flexed.
    let shin = [
        low(-0.029, calf * 0.701),
        low(0.187, calf * if slim { 0.742 } else { 0.889 }),
        low(0.333, calf * if slim { 0.826 } else { 0.919 }),
        low(0.599, calf * if slim { 1.046 } else { 0.993 }),
        low(0.717, calf * if slim { 1.031 } else { 0.988 }),
        low(0.848, calf * 0.964),
        low(0.945, radius * if slim { 0.721 } else { 0.834 }),
        up(0., radius * if slim { 0.746 } else { 0.849 }),
    ];
    let first = m.positions.len();
    if short && d.cut != Cut::Race {
        // Stop the thigh under the hem, even when the knee is raised.
        let mut skin = [up(hem + 0.04, radius * 0.913); 10];
        skin[..8].copy_from_slice(&shin);
        skin[8] = up(hem * 0.592, radius * 0.819);
        m.loft(sock, Quat::IDENTITY, 15, 0.95, &skin);
        if !tights {
            m.finish(first, Layer::Skin);
        }
        if skirt {
            // Fitted lining under a moving skirt. The flared shorts cuff
            // otherwise breaks through the front panel as the thigh rises.
            let lining = [(hem, 0.91), (0.683, 0.964), (0.934, 0.941), (1.12, 0.82)]
                .map(|(t, w)| up(t, w * radius));
            m.loft(d.bottom, Quat::IDENTITY, 14, 0.95, &lining);
        } else {
            let rings = [
                (hem, 1.061),
                (hem + 0.055, 1.137),
                (0.746, 1.137),
                (0.983, 1.094),
                (1.141, 1.006),
            ]
            .map(|(t, w)| up(t, w * radius));
            m.loft(d.bottom, Quat::IDENTITY, 16, 0.85, &rings);
            m.loft(
                shade(d.bottom, 1.155),
                Quat::IDENTITY,
                16,
                0.84,
                &[
                    up(hem - 0.028, radius * 1.126),
                    up(hem, radius * 1.175),
                    up(hem + 0.119, radius * 1.165),
                    up(hem + 0.144, radius * 1.114),
                ],
            );
        }
    } else {
        let mut leg_rings = [shin[0]; 13];
        leg_rings[..8].copy_from_slice(&shin);
        let thigh = [
            (0.167, 0.884),
            (0.378, 0.94),
            (0.647, 1.065),
            (0.902, 1.108),
            (1.177, 0.996),
        ];
        leg_rings[8..].copy_from_slice(&thigh.map(|(t, h)| up(t, radius * h)));
        let cloth = if sandal {
            // The cropped trouser and bare ankle meet inside the raised cuff.
            m.loft(d.skin, Quat::IDENTITY, 15, 0.96, &shin[..5]);
            m.finish(first, Layer::Skin);
            leg_rings[3] = low(0.637, 0.165);
            leg_rings[4] = low(0.738, 0.174);
            &leg_rings[3..]
        } else {
            &leg_rings[..]
        };
        if !sandal && matches!(d.source, "mn_player_m" | "mn_player_f") {
            super::super::authored_body::trousers(m, d, s, leg, radius, calf, waistband);
        } else {
            m.loft(sock, Quat::IDENTITY, 15, 0.915, cloth);
            if short && !tights {
                m.finish(first, Layer::Skin);
            }
        }
    }
    if waistband.is_some() {
        super::smooth_trouser_front(m, first);
    }
    if cargo && !short {
        let p = knee.lerp(hip, 0.56) + v(0.154 * s, 0.0, 0.118);
        m.block(leg, shade(d.bottom, 0.773), p, v(0.112, 0.126, 0.088));
        m.block(
            leg,
            shade(d.bottom, 1.126),
            p + v(0., 0.094, 0.009),
            v(0.121, 0.057, 0.094),
        );
        m.oval(
            leg,
            d.accent,
            p + v(0., 0.076, 0.106),
            v(0.024, 0.023, 0.014),
        );
    }
    if short && !bare && d.mark != Mark::Monarch {
        if d.mark == Mark::Whistle {
            for (lo, hi, col) in [(0.509, 0.541, d.top), (0.572, 0.618, d.accent)] {
                m.loft(
                    col,
                    Quat::IDENTITY,
                    14,
                    0.92,
                    &[low(lo, 0.16), low(hi, 0.162)],
                );
            }
        }
        let h = if d.mark == Mark::Whistle || photographer {
            0.753
        } else {
            0.409
        };
        m.loft(
            WHITE,
            Quat::IDENTITY,
            14,
            0.92,
            &[low(0.049, 0.127), low(h * 0.645, 0.153), low(h, 0.161)],
        );
        m.loft(
            if d.mark == Mark::Whistle {
                0xf5d9b2
            } else {
                d.accent
            },
            Quat::IDENTITY,
            14,
            0.89,
            &[
                low(h - 0.091, 0.164),
                low(h - 0.068, 0.171),
                low(h, 0.171),
                low(h + 0.023, 0.162),
            ],
        );
    } else if !short && !boot {
        let t = if sandal { 0.679 } else { 0.268 };
        let c = if sandal {
            d.top
        } else {
            shade(d.bottom, 0.835)
        };
        let w = if sandal { 0.165 } else { calf };
        m.loft(
            c,
            Quat::IDENTITY,
            15,
            0.9,
            &[
                low(t - 0.071, w * 0.926),
                low(t - 0.047, w * 1.14),
                low(t + 0.101, w * 1.155),
                low(t + 0.121, w * 1.027),
            ],
        );
    }
    if boot || d.mark == Mark::Spark {
        let shaft = m.positions.len();
        let tall = matches!(
            d.cut,
            Cut::Formal | Cut::Coat | Cut::Tunic | Cut::Police | Cut::Robe
        );
        let h = if tall {
            0.79
        } else if short {
            0.281
        } else {
            0.435
        };
        let w = if full {
            0.201
        } else if short {
            0.155
        } else {
            0.18
        };
        m.loft(
            d.boots,
            Quat::IDENTITY,
            16,
            0.881,
            &[
                low(-0.031, w * 0.808),
                low(h * 0.319, w * 0.929),
                low(h * 0.857, w),
                low(h, w),
            ],
        );
        let leather = if d.mark == Mark::Scarf || d.mark == Mark::Armor {
            0x915337
        } else {
            shade(d.boots, 1.226)
        };
        m.loft(
            leather,
            Quat::IDENTITY,
            16,
            0.871,
            &[
                low(h - 0.083, w * 1.022),
                low(h - 0.065, w * 1.098),
                low(h + 0.043, w * 1.114),
                low(h + 0.071, w * 1.024),
            ],
        );
        m.finish(shaft, Layer::Leather);
        if !short {
            let p = ankle.lerp(knee, h) + v(0.11 * s, 0., w * 0.926);
            m.block(leg + 1, GOLD, p, v(0.038, 0.026, 0.019));
        }
    }
    let foot = leg + 2;
    let x = ankle.x + 0.014 * s;
    let shoe = if bare || sandal { d.skin } else { d.boots };
    let sport = !boot
        && !bare
        && !sandal
        && matches!(
            d.cut,
            Cut::Track | Cut::Shorts | Cut::Jersey | Cut::Jacket | Cut::Shirt
        );
    let sole = if sport {
        0xffebce
    } else if bare {
        shade(shoe, 0.938)
    } else {
        0x211c29
    };
    if sport && matches!(d.source, "mn_player_m" | "mn_player_f") {
        super::super::authored_wardrobe::shoe(m, d, s);
        return;
    }
    let ring = |(y, w, z, f)| Ring::at(foot, v(x, y, f), w, z);
    let shape = [
        (0.039, 0.168, 0.302, 0.019),
        (0.093, 0.192, 0.324, 0.026),
        (0.148, 0.189, 0.311, 0.017),
        (0.194, 0.178, 0.278, 0.001),
        (0.23, 0.163, 0.197, -0.063),
        (0.285, 0.14, 0.139, -0.115),
    ];
    let upper = m.positions.len();
    m.loft(shoe, Quat::IDENTITY, 16, 0.783, &shape.map(ring));
    m.finish(upper, if bare || sandal { Layer::Skin } else { Layer::Leather });
    let outsole = m.positions.len();
    m.loft(
        sole,
        Quat::IDENTITY,
        16,
        0.704,
        &[
            (0., 0.172, 0.307, 0.026),
            (0.019, 0.192, 0.328, 0.026),
            (0.061, 0.194, 0.326, 0.026),
            (0.078, 0.184, 0.32, 0.026),
        ]
        .map(ring),
    );
    if bare {
        m.finish(outsole, Layer::Skin);
        return;
    }
    if sandal {
        let straps = m.positions.len();
        for z in [0.202, -0.029] {
            m.block(foot, d.boots, v(x, 0.135, z), v(0.191, 0.076, 0.047));
        }
        m.finish(straps, Layer::Leather);
        return;
    }
    let lace = if sport {
        WHITE
    } else if d.mark == Mark::Whistle {
        INK
    } else if matches!(d.mark, Mark::Beard | Mark::Scarf) {
        GOLD
    } else {
        shade(shoe, 1.516)
    };
    let tongue = m.positions.len();
    m.turned(
        foot,
        shade(shoe, 0.762),
        v(x, 0.223, 0.113),
        v(0.112, 0.035, 0.176),
        Quat::from_rotation_x(0.47),
    );
    m.finish(tongue, Layer::Leather);
    // Lace crossings sit on the tongue. Tuck the ends under the two
    // facings so the loop reads cleanly at field distance.
    let tied = sport
        || matches!(
            d.mark,
            Mark::Whistle | Mark::Spark | Mark::Pack | Mark::Net | Mark::Scarf
        );
    if tied {
        for side in [-1., 1.] {
            let facing = m.positions.len();
            m.line(
                foot,
                shade(shoe, 1.12),
                v(x + side * 0.102, 0.201, 0.241),
                v(x + side * 0.099, 0.286, 0.065),
                0.025,
            );
            m.finish(facing, Layer::Leather);
            for i in 0..2 {
                let p = v(x, 0.215 + i as f32 * 0.033, 0.218 - i as f32 * 0.074);
                m.line(
                    foot,
                    lace,
                    p + v(0.097 * side, 0.005 * side, 0.),
                    p + v(-0.097 * side, 0.033 + 0.005 * side, -0.074),
                    0.012,
                );
            }
        }
        let collar = [
            (0.081, 0.173, 0.105),
            (0.116, 0.18, 0.112),
            (0.238, 0.132, 0.099),
            (0.259, 0.124, 0.09),
        ]
        .map(|(y, w, z)| Ring::at(foot, v(x, y, -0.193), w, z));
        let lining = m.positions.len();
        m.loft(shade(shoe, 0.79), Quat::IDENTITY, 12, 0.76, &collar);
        m.finish(lining, Layer::Leather);
    } else {
        for i in 0..3 {
            let t = i as f32;
            let p = v(x, 0.217 + t * 0.029, 0.22 - t * 0.065);
            m.line(
                foot,
                lace,
                p - v(0.091, 0.007, 0.012),
                p + v(0.091, 0.007, -0.012),
                0.015,
            );
        }
    }

    if sport {
        m.oval(foot, WHITE, v(x, 0.132, 0.271), v(0.168, 0.063, 0.083));
        m.line(
            foot,
            d.accent,
            v(x + 0.164 * s, 0.1, 0.126),
            v(x + 0.171 * s, 0.191, -0.044),
            0.029,
        );
    }
}
