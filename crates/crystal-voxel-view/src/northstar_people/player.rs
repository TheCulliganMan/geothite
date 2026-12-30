//! A personalized outfit reuses the same garment, boot and attachment
//! geometry as the regional cast. All positions are in the human bind pose.

use bevy::math::{Quat, Vec3, vec3 as v};
use crystal_render_api::{
    PlayerBag, PlayerBottoms, PlayerBuild, PlayerEmblem, PlayerHair, PlayerHeadwear, PlayerJacket,
    PlayerStyle,
};

use super::clothes::{Bodice, GOLD, INK, WHITE};
use super::designs::{Cut, Design, Hair, Hat, Mark};
use super::surface::{CHEST, Figure, HIPS, Ring, SHOULDERS, shade};
use super::{clothes, face, gear};
#[path = "player_fit.rs"]
mod fit;

pub(super) fn color([r, g, b]: [u8; 3]) -> u32 {
    u32::from_be_bytes([0, r, g, b])
}

/// The original trainers have no stored customization. Give them the same
/// portrait, garment fit and embroidered pack as a player from the editor.
/// No choice is written back to a save, and explicit designs still win.
pub(super) fn starter(base: &Design) -> Figure {
    use crystal_render_api::{PlayerExpression, PlayerEyes, PlayerGlasses, PlayerMarks};
    let rgb = |paint: u32| {
        let [_, r, g, b] = paint.to_be_bytes();
        [r, g, b]
    };
    let style = PlayerStyle {
        skin: rgb(base.skin),
        hair: rgb(base.hair_color),
        coat: rgb(base.top),
        trim: rgb(if base.female { 0xbc344a } else { 0x233e62 }),
        haircut: if base.female {
            PlayerHair::Ponytail
        } else {
            PlayerHair::Sweep
        },
        headwear: if base.female {
            PlayerHeadwear::Beanie
        } else {
            PlayerHeadwear::Cap
        },
        eyes: PlayerEyes::Soft,
        iris: rgb(if base.female { 0x815638 } else { 0x25637b }),
        marks: PlayerMarks::None,
        glasses: PlayerGlasses::None,
        expression: PlayerExpression::Smile,
        build: PlayerBuild::Medium,
        jacket: if base.female {
            PlayerJacket::Hoodie
        } else {
            PlayerJacket::Parka
        },
        bottoms: PlayerBottoms::Pants,
        pants: rgb(base.bottom),
        boots: rgb(base.boots),
        bag: PlayerBag::Pack,
        emblem: PlayerEmblem::Star,
    };
    let front = (style.headwear == PlayerHeadwear::Cap).then_some(base.trim);
    dressed(base, style, front)
}

pub(super) fn figure(base: &Design, style: PlayerStyle) -> Figure {
    dressed(base, style, None)
}

fn dressed(base: &Design, style: PlayerStyle, cap_front: Option<u32>) -> Figure {
    let design = Design {
        source: base.source,
        female: base.female,
        height: base.height,
        width: match style.build {
            PlayerBuild::Slim => 0.90,
            PlayerBuild::Medium => base.width,
            PlayerBuild::Broad => 1.12,
        },
        skin: color(style.skin),
        hair_color: color(style.hair),
        top: color(style.coat),
        trim: if style.jacket == PlayerJacket::Shell {
            color(style.trim)
        } else {
            base.trim
        },
        accent: color(style.trim),
        boots: color(style.boots),
        bottom: color(style.pants),
        hair: match style.haircut {
            PlayerHair::Sweep => Hair::Shag,
            PlayerHair::Curls => Hair::Puffs,
            PlayerHair::Bob => Hair::Bob,
            PlayerHair::Crop => Hair::Crop,
            PlayerHair::Ponytail => Hair::Pony,
            PlayerHair::Braids => Hair::Braids,
            // These styles bypass the cast's scalp and fringe entirely.
            PlayerHair::Bald | PlayerHair::HighPony => base.hair,
        },
        hat: match style.headwear {
            PlayerHeadwear::None => Hat::None,
            PlayerHeadwear::Cap => Hat::Cap,
            PlayerHeadwear::Beanie => Hat::Knit,
            PlayerHeadwear::Band => Hat::Band,
        },
        cut: match style.jacket {
            PlayerJacket::Parka => Cut::Jacket,
            PlayerJacket::Hoodie | PlayerJacket::Fleece | PlayerJacket::Shell => Cut::Track,
            PlayerJacket::Vest => Cut::Vest,
            PlayerJacket::Cape => Cut::Blazer,
        },
        mark: match style.bag {
            PlayerBag::Pack => Mark::Pack,
            PlayerBag::Sling => Mark::Bag,
            PlayerBag::Pouch | PlayerBag::None => Mark::Pin,
        },
    };
    let mut m = Figure::default();
    let body = clothes::outfit(&mut m, &design, Some(style.bottoms));
    face::face(&mut m, &design, Some(style), cap_front);
    outerwear(&mut m, &design, &body, style);
    match style.bag {
        PlayerBag::Pack | PlayerBag::Sling => gear::build(&mut m, &design, &body),
        PlayerBag::Pouch => {
            let baggage = m.positions.len();
            let belt = if style.bottoms == PlayerBottoms::Skirt {
                1.635
            } else {
                1.466
            };
            body.band(&mut m, INK, belt, 0.045, 0.037);
            let depth = body.front(0., belt - 0.028, 0.).z;
            m.block(
                HIPS,
                design.accent,
                v(0., belt - 0.028, depth + 0.073),
                v(0.237, 0.126, 0.094),
            );
            m.block(
                HIPS,
                shade(design.accent, 0.76),
                v(0., belt + 0.012, depth + 0.157),
                v(0.224, 0.037, 0.027),
            );
            m.block(
                HIPS,
                GOLD,
                v(-0.122, belt - 0.011, depth + 0.192),
                v(0.018, 0.037, 0.011),
            );
            m.finish(baggage, super::detail::Layer::Leather);
        }
        PlayerBag::None => {}
    }
    if style.emblem != PlayerEmblem::None {
        let breast = if style.bag == PlayerBag::Pack {
            body.front(0.211, 2.175, 0.084)
        } else {
            body.front(0.164, 2.115, 0.064)
        };
        // Stand the patch just proud of straps, with its backing anchored
        // through the thickest collar or seam to the chest.
        m.oval(CHEST, INK, breast - Vec3::Z * 0.053, v(0.090, 0.090, 0.067));
        patch(&mut m, style.emblem, breast, 1.);
        if style.bag == PlayerBag::Pack {
            let embroidery = m.positions.len();
            patch(&mut m, style.emblem, v(0., 1.848, -0.736), -1.);
            m.finish(embroidery, super::detail::Layer::Pack);
        }
    }
    fit::tailor(&mut m, style);
    if style.haircut == PlayerHair::HighPony {
        let hair = m.positions.len();
        face::high_pony(&mut m, &design);
        m.finish(hair, super::detail::Layer::Hair);
    }
    m
}

fn outerwear(m: &mut Figure, d: &Design, body: &Bodice, style: PlayerStyle) {
    match style.jacket {
        PlayerJacket::Parka | PlayerJacket::Vest => {}
        PlayerJacket::Hoodie => {
            m.oval(
                SHOULDERS,
                shade(d.top, 0.78),
                v(0., 2.334, -0.29),
                v(0.402, 0.291, 0.205),
            );
            for side in [-1., 1.] {
                body.paint(
                    m,
                    d.accent,
                    side,
                    0.044,
                    &[
                        (2.04, 0.053, 0.085),
                        (2.19, 0.069, 0.101),
                        (2.34, 0.081, 0.113),
                        (2.42, 0.106, 0.138),
                    ],
                );
                m.oval(
                    CHEST,
                    GOLD,
                    body.front(side * 0.069, 2.04, 0.054),
                    v(0.023, 0.035, 0.022),
                );
            }
        }
        PlayerJacket::Fleece => {
            m.oval(SHOULDERS, d.accent, v(0., 2.442, 0.), v(0.382, 0.091, 0.31));
            body.paint(
                m,
                shade(d.top, 0.68),
                1.,
                0.038,
                &[
                    (1.86, -0.027, 0.027),
                    (2.08, -0.027, 0.027),
                    (2.30, -0.027, 0.027),
                ],
            );
            m.block(
                CHEST,
                d.accent,
                body.front(0., 2.249, 0.055),
                v(0.037, 0.058, 0.019),
            );
        }
        PlayerJacket::Cape => gear::cloak(m, d),
        PlayerJacket::Shell => {
            // Rain shell with a raised two-tone collar, sealed centre zip,
            // angled hand pockets and a reflective strip across the yoke.
            let stand = |(y, w, z)| Ring::at(SHOULDERS, v(0., y, -0.018), w, z);
            m.loft(
                d.top,
                Quat::IDENTITY,
                24,
                0.83,
                &[
                    (2.394, 0.362, 0.302),
                    (2.471, 0.312, 0.289),
                    (2.564, 0.326, 0.292),
                    (2.603, 0.294, 0.271),
                ]
                .map(stand),
            );
            m.loft(
                d.accent,
                Quat::IDENTITY,
                24,
                0.83,
                &[
                    (2.541, 0.327, 0.296),
                    (2.577, 0.338, 0.302),
                    (2.603, 0.316, 0.295),
                    (2.613, 0.284, 0.268),
                ]
                .map(stand),
            );
            let hem = if style.bottoms == PlayerBottoms::Skirt {
                1.579
            } else {
                1.385
            };
            let tape = [hem, 1.674, 1.851, 2.027, 2.139, 2.253, 2.366];
            body.paint(m, INK, 1., 0.044, &tape.map(|y| (y, -0.034, 0.034)));
            body.paint(m, d.accent, 1., 0.053, &tape.map(|y| (y, -0.016, 0.016)));
            body.band(m, d.accent, hem, 0.034, 0.029);
            m.line(
                SHOULDERS,
                INK,
                body.front(0., 2.366, 0.051),
                v(0., 2.582, 0.286),
                0.026,
            );
            m.hoop(SHOULDERS, GOLD, v(0., 2.501, 0.321), 0.034, 0.046, 0.012);
            for s in [-1., 1.] {
                body.paint(
                    m,
                    d.accent,
                    s,
                    0.047,
                    &[
                        (2.18, 0.052, 0.105),
                        (2.236, 0.156, 0.241),
                        (2.287, 0.277, 0.379),
                        (2.322, 0.338, 0.364),
                    ],
                );
                body.paint(
                    m,
                    INK,
                    s,
                    0.043,
                    &[(1.642, 0.136, 0.186), (1.826, 0.265, 0.315)],
                );
                body.paint(
                    m,
                    d.accent,
                    s,
                    0.05,
                    &[(1.642, 0.141, 0.163), (1.826, 0.27, 0.292)],
                );
            }
        }
    }
}

fn patch(m: &mut Figure, emblem: PlayerEmblem, center: Vec3, side: f32) {
    let point = |x: f32, y: f32| center + v(0.088 * side * x, 0.088 * y, 0.038 * side);
    m.oval(CHEST, INK, center, v(0.121, 0.121, 0.035));
    match emblem {
        PlayerEmblem::Star => star(m, CHEST, point(0., 0.), 0.089, GOLD),
        PlayerEmblem::Heart => {
            for sign in [-1., 1.] {
                m.turned(
                    CHEST,
                    0xff6778,
                    point(0.31 * sign, 0.),
                    v(0.045, 0.079, 0.012),
                    Quat::from_rotation_z(-0.63 * sign),
                );
            }
        }
        PlayerEmblem::Pine => {
            m.line(CHEST, WHITE, point(0., -0.89), point(0., 0.69), 0.012);
            for sign in [-1., 1.] {
                m.taper(
                    CHEST,
                    0x6adda6,
                    point(0., 0.69),
                    point(0.52 * sign, 0.04),
                    0.022,
                    0.014,
                );
                m.taper(
                    CHEST,
                    0x6adda6,
                    point(0., 0.20),
                    point(0.69 * sign, -0.50),
                    0.029,
                    0.014,
                );
            }
        }
        PlayerEmblem::Moon => {
            m.oval(CHEST, WHITE, point(0., 0.), v(0.073, 0.073, 0.011));
            m.oval(
                CHEST,
                INK,
                point(0.32, 0.25) + v(0., 0., 0.012 * side),
                v(0.061, 0.061, 0.009),
            );
        }
        PlayerEmblem::Bolt => {
            m.taper(
                CHEST,
                GOLD,
                point(0.32, 0.92),
                point(-0.45, 0.),
                0.012,
                0.028,
            );
            m.line(CHEST, GOLD, point(-0.45, 0.), point(0.45, 0.), 0.021);
            m.taper(
                CHEST,
                GOLD,
                point(0.45, 0.),
                point(-0.32, -0.92),
                0.028,
                0.012,
            );
        }
        PlayerEmblem::None => {}
    }
}

fn star(m: &mut Figure, joint: u16, center: Vec3, radius: f32, pigment: u32) {
    for i in 0..5 {
        let (x, y) = (i as f32 * std::f32::consts::TAU / 5.).sin_cos();
        m.taper(
            joint,
            pigment,
            center,
            center + radius * v(x, y, 0.),
            radius * 0.38,
            radius * 0.04,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::designs::CAST;
    use super::super::surface::{BONES, HEAD};
    use super::*;
    use crystal_render_api::{PlayerExpression, PlayerEyes, PlayerGlasses, PlayerMarks};

    fn sample(i: usize) -> PlayerStyle {
        PlayerStyle {
            skin: [221, 148, 120],
            hair: [85, 39, 21],
            coat: [39, 72, 183],
            trim: [224, 75, 51],
            iris: [63, 150, 105],
            pants: [38, 54, 80],
            boots: [89, 63, 45],
            haircut: [
                PlayerHair::Sweep,
                PlayerHair::Curls,
                PlayerHair::Bob,
                PlayerHair::Crop,
                PlayerHair::Ponytail,
                PlayerHair::Braids,
                PlayerHair::Bald,
                PlayerHair::HighPony,
            ][i],
            headwear: [
                PlayerHeadwear::None,
                PlayerHeadwear::Band,
                PlayerHeadwear::Cap,
                PlayerHeadwear::Beanie,
            ][i % 4],
            eyes: [
                PlayerEyes::Open,
                PlayerEyes::Soft,
                PlayerEyes::Bold,
                PlayerEyes::Happy,
                PlayerEyes::Wink,
            ][i % 5],
            expression: [
                PlayerExpression::Smile,
                PlayerExpression::Calm,
                PlayerExpression::Focus,
                PlayerExpression::Wow,
                PlayerExpression::Grin,
            ][i % 5],
            glasses: [
                PlayerGlasses::None,
                PlayerGlasses::Round,
                PlayerGlasses::Shades,
                PlayerGlasses::Square,
                PlayerGlasses::Visor,
            ][i % 5],
            marks: [
                PlayerMarks::None,
                PlayerMarks::Star,
                PlayerMarks::Blush,
                PlayerMarks::Specks,
                PlayerMarks::Stripe,
            ][i % 5],
            build: [PlayerBuild::Slim, PlayerBuild::Broad, PlayerBuild::Medium][i % 3],
            jacket: [
                PlayerJacket::Parka,
                PlayerJacket::Cape,
                PlayerJacket::Vest,
                PlayerJacket::Hoodie,
                PlayerJacket::Fleece,
                PlayerJacket::Shell,
            ][i % 6],
            bottoms: [
                PlayerBottoms::Pants,
                PlayerBottoms::Skirt,
                PlayerBottoms::Cargo,
                PlayerBottoms::Shorts,
            ][i % 4],
            bag: [
                PlayerBag::Pack,
                PlayerBag::Sling,
                PlayerBag::Pouch,
                PlayerBag::None,
            ][i % 4],
            emblem: [
                PlayerEmblem::Star,
                PlayerEmblem::Heart,
                PlayerEmblem::Pine,
                PlayerEmblem::Moon,
                PlayerEmblem::Bolt,
                PlayerEmblem::None,
            ][i % 6],
        }
    }

    #[test]
    fn player_design_matches_the_authored_trainers_parka_and_pack() {
        let base = CAST.iter().find(|d| d.source == "mn_player_m").unwrap();
        let mut authored = Figure::default();
        let body = clothes::build(&mut authored, base);
        gear::build(&mut authored, base, &body);
        let custom = figure(
            base,
            PlayerStyle {
                build: PlayerBuild::Medium,
                jacket: PlayerJacket::Parka,
                bottoms: PlayerBottoms::Pants,
                bag: PlayerBag::Pack,
                emblem: PlayerEmblem::None,
                ..sample(0)
            },
        );
        // The personalized fit can taper sleeves and trousers, preserving
        // the authored topology, joint bindings and foot contacts.
        let mut outfit = custom
            .joints
            .iter()
            .enumerate()
            .filter(|(_, b)| b[0] != HEAD);
        for i in 0..authored.positions.len() {
            let (j, bones) = outfit.next().expect("missing garment vertex");
            let reference = Vec3::from_array(authored.positions[i]);
            let fitted = Vec3::from_array(custom.positions[j]);
            assert!(reference.distance(fitted) < 0.10);
            if reference.y < 0.02 {
                assert_eq!(reference, fitted);
            }
            assert_eq!(*bones, authored.joints[i]);
            assert_eq!(custom.weights[j], authored.weights[i]);
        }
        assert!(outfit.next().is_none());
    }

    #[test]
    fn male_trouser_front_covers_both_upper_thighs_below_the_jacket() {
        use super::super::surface::SIDES;

        let base = CAST
            .iter()
            .find(|d| d.source == "mn_player_m")
            .expect("male field lead");
        for build in [PlayerBuild::Slim, PlayerBuild::Medium, PlayerBuild::Broad] {
            for bottoms in [
                PlayerBottoms::Pants,
                PlayerBottoms::Shorts,
                PlayerBottoms::Cargo,
            ] {
                let model = figure(
                    base,
                    PlayerStyle {
                        build,
                        bottoms,
                        ..sample(0)
                    },
                );
                // Measure the exposed rise, excluding the side pockets and coat.
                let points = || {
                    model
                        .positions
                        .iter()
                        .zip(&model.joints)
                        .filter_map(|(p, joints)| {
                            let [x, y, z] = *p;
                            ((1.16..1.31).contains(&y) && z > 0. && x.abs() < 0.25)
                                .then_some((joints[0], x, z))
                        })
                };
                let panel = points()
                    .filter_map(|(bone, x, z)| (bone == HIPS && x.abs() < 0.001).then_some(z))
                    .reduce(f32::min)
                    .expect("centre panel");
                for (_, _, thigh) in SIDES {
                    let leg = points()
                        .filter_map(|(bone, _, z)| (bone == thigh).then_some(z))
                        .reduce(f32::max)
                        .expect("upper leg");
                    assert!(
                        (0.0..0.08).contains(&(panel - leg)),
                        "{build:?} {bottoms:?} panel {panel} and leg {leg}"
                    );
                }
            }
        }
    }

    #[test]
    fn high_pony_grows_from_the_shaved_crown_and_falls_over_one_shoulder() {
        for source in ["mn_player_m", "mn_player_f"] {
            let base = CAST
                .iter()
                .find(|d| d.source == source)
                .expect("field lead");
            for headwear in [
                PlayerHeadwear::None,
                PlayerHeadwear::Cap,
                PlayerHeadwear::Beanie,
                PlayerHeadwear::Band,
            ] {
                let style = PlayerStyle {
                    haircut: PlayerHair::Bald,
                    headwear,
                    hair: [199, 75, 49],
                    ..sample(0)
                };
                let shaved = figure(base, style);
                let pony = PlayerStyle {
                    haircut: PlayerHair::HighPony,
                    ..style
                };
                let red = figure(base, pony);
                let blue = figure(
                    base,
                    PlayerStyle {
                        hair: [37, 97, 183],
                        ..pony
                    },
                );
                assert_eq!(red.positions, blue.positions);
                assert_eq!(red.joints, blue.joints);
                let top = shaved.positions.iter().map(|p| p[1]).reduce(f32::max).expect("head");
                if headwear == PlayerHeadwear::None {
                    assert_eq!(
                        shaved.positions.as_slice(),
                        &red.positions[..shaved.positions.len()]
                    );
                    assert!((3.39..3.43).contains(&top));
                }
                let mut crest = false;
                let mut tip = false;
                for (i, &[x, y, z]) in red.positions.iter().enumerate() {
                    if red.colors[i] == blue.colors[i] {
                        continue;
                    }
                    let bones = red.joints[i];
                    crest |= bones[0] == HEAD && x > 0.12 && y > top + 0.13;
                    tip |= bones[..2] == [SHOULDERS, CHEST]
                        && red.weights[i][1] > 0.99
                        && x > 0.15
                        && z > 0.33
                        && y < 1.95;
                }
                assert!(
                    crest && tip,
                    "{source} {headwear:?} lacks a dyed crest or tip"
                );
            }
        }
    }

    #[test]
    fn player_designs_preserve_weighted_joint_and_mesh_invariants() {
        for base in CAST
            .iter()
            .filter(|d| matches!(d.source, "mn_player_m" | "mn_player_f"))
        {
            for i in 0..8 {
                let style = sample(i);
                let f = figure(base, style);
                let n = f.positions.len();
                assert!((1001..=24_000).contains(&n), "{n} vertices for {style:?}");
                assert_eq!(
                    [
                        f.normals.len(),
                        f.colors.len(),
                        f.joints.len(),
                        f.weights.len()
                    ],
                    [n; 4]
                );
                assert!(f.indices.iter().all(|&j| (j as usize) < n));
                assert!(f.positions.iter().flatten().all(|v| v.is_finite()));
                assert!(
                    f.normals
                        .iter()
                        .all(|n| Vec3::from_array(*n).is_normalized())
                );
                assert!(
                    f.joints
                        .iter()
                        .flatten()
                        .all(|&j| (j as usize) < BONES.len())
                );
                assert!(
                    f.weights
                        .iter()
                        .all(|w| (w.iter().sum::<f32>() - 1.).abs() < 0.0001)
                );
            }
        }
    }
}
