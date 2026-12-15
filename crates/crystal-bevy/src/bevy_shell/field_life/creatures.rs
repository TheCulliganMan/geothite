//! Short gestures for the actual shoreline, story and partner sprites.
//! Let the installed bank supply both poses, including the shiny palette.

use crystal_core::world::map::Direction;

pub(super) struct Pose {
    pub(super) alternate: bool,
    pub(super) accent: Accent,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum Accent {
    Chorus(u8),
    Paddle(u8),
    Chuff(u8),
    TwinStacks(u8),
    Current(u8),
    Chips(u8),
    Leaf(u8),
    Petal(u8),
    Ember(u8),
}

pub(super) fn pose(species: &str, tick: u64) -> Option<Pose> {
    // A second call follows the first on the pond. The heavier tail
    // strikes have a long recovery, while the current never quite settles.
    let (period, gesture, duration, interval): (u64, fn(u8) -> Accent, u64, u64) = match species {
        "CHORIP" | "CHOIRBOG" => (47, Accent::Chorus, 2, 8),
        "LOOBIT" | "YODELOON" | "REVERLOON" => (36, Accent::Paddle, 2, 9),
        "BIRCHIT" | "PORTABEAU" | "VOYAGEAR" => (49, Accent::Paddle, 3, 0),
        "TUGGET" => (42, Accent::Chuff, 2, 8),
        "LAKERNAUT" => (56, Accent::TwinStacks, 3, 0),
        "KETTLURK" => (15, Accent::Current, 3, 0),
        "CASTOROCK" | "CASTOROAR" => (63, Accent::Chips, 2, 0),
        "VERGLOOM" => (72, Accent::Leaf, 4, 0),
        "POUCHID" | "SLIPPERINA" | "CYPRIELLE" => (52, Accent::Petal, 3, 0),
        "KINDLIT" | "RIMEPELT" | "BOREALYNX" => (27, Accent::Ember, 2, 0),
        _ => return None,
    };
    let mut elapsed = tick % period;
    if interval != 0 && elapsed >= interval {
        elapsed -= interval;
    }
    let beat = elapsed / duration;
    if beat >= 3 {
        return None;
    }
    let accent = gesture(beat as u8);
    Some(Pose {
        alternate: beat == 1 || (beat == 0 && matches!(accent, Accent::Paddle(_))),
        accent,
    })
}

impl Accent {
    pub(super) fn draw(self, pixels: &mut [[u8; 4]], direction: Direction) {
        // Limit marks to transparent pixels. Legs, eyes and carried parts
        // always come from the installed drawing, even on a custom sheet.
        let mut dab = |x: usize, y: usize, rgb: [u8; 3]| {
            let x = if direction == Direction::Right { 15 - x } else { x };
            let target = &mut pixels[16 * y + x];
            if target[3] == 0 {
                *target = [rgb[0], rgb[1], rgb[2], 255];
            }
        };
        let light = [232, 255, 250];
        let aqua = [100, 202, 216];
        let teal = [39, 103, 129];
        match self {
            Self::Chorus(beat) => {
                let r = usize::from(beat);
                for x in [2 - r, 13 + r] {
                    dab(x, 8, aqua);
                    dab(x, 9, light);
                    dab(x, 10, aqua);
                    let inner = if x < 8 { x + 1 } else { x - 1 };
                    dab(inner, 7, teal);
                    dab(inner, 11, teal);
                }
            }
            Self::Paddle(beat) => {
                let edge = 3 - usize::from(beat);
                for x in [edge, 15 - edge] {
                    dab(x, 13, light);
                    dab(x, 14, teal);
                    dab(if x < 8 { x - 1 } else { x + 1 }, 13, aqua);
                }
                if beat == 1 {
                    dab(1, 11, light);
                    dab(14, 12, aqua);
                }
            }
            Self::Chuff(beat) | Self::TwinStacks(beat) => {
                // Steam leaves the orange stack tips, curls outward, then
                // breaks up. In profile the two vents overlap at the stern.
                let twin = matches!(self, Self::TwinStacks(_));
                let side = matches!(direction, Direction::Left | Direction::Right);
                let vents: &[(usize, usize)] = match (twin, side) {
                    (false, false) => &[(9, 2)],
                    (false, true) => &[(8, 2)],
                    (true, false) => &[(5, 3), (10, 3)],
                    (true, true) => &[(8, 3), (11, 3)],
                };
                let mist = [159, 188, 203];
                let warm = [255, 232, 187];
                for &(x, y) in vents {
                    let outward = |n: usize| if x < 8 { x - n } else { x + n };
                    match beat {
                        0 => {
                            dab(x, y, warm);
                            dab(outward(1), y, mist);
                            dab(x, y - 1, light);
                        }
                        1 => {
                            dab(x, y - 1, mist);
                            dab(outward(1), y - 1, light);
                            dab(outward(1), y - 2, light);
                            dab(outward(2), y - 1, mist);
                            dab(outward(2), y - 2, light);
                        }
                        _ => {
                            dab(outward(2), 0, mist);
                            dab(outward(3), 0, light);
                            dab(outward(4), 1, mist);
                        }
                    }
                }
                // The boiler kick pushes a pair of low bow waves outwards.
                // Leave a gap at the feet as the foam flattens into wakes.
                let edge = (if twin { 3 } else { 4 }) - usize::from(beat);
                for x in [edge, 15 - edge] {
                    let outside = if x < 8 { x - 1 } else { x + 1 };
                    dab(x, 14, if beat == 2 { aqua } else { light });
                    dab(outside, 14, aqua);
                    dab(x, 15, teal);
                    if twin {
                        dab(if x < 8 { x + 1 } else { x - 1 }, 15, aqua);
                    }
                    if beat == 1 {
                        dab(outside, 13, light);
                    }
                }
            }
            Self::Current(beat) => {
                let rise = usize::from(beat) * 3;
                for (x, y) in [(1, 8 - rise), (13, 12 - rise)] {
                    dab(x, y, light);
                    dab(x + 1, y, aqua);
                    dab(x, y + 1, teal);
                    dab(x + 1, y + 1, aqua);
                }
            }
            Self::Chips(beat) => {
                let x = 12 + usize::from(beat);
                let y = [13, 11, 14][usize::from(beat)];
                dab(x, y, [252, 206, 118]);
                dab(x + 1, y + 1, [133, 86, 65]);
                dab(15 - x, y + 1, [175, 133, 104]);
            }
            Self::Leaf(beat) | Self::Petal(beat) => {
                let (glow, shade) = if matches!(self, Self::Leaf(_)) {
                    ([168, 194, 88], [56, 110, 62])
                } else {
                    ([255, 212, 224], [215, 82, 124])
                };
                let i = usize::from(beat);
                let (x, y) = [(12, 1), (14, 6), (13, 12)][i];
                dab(x, y, glow);
                dab(x + 1, y, shade);
                dab(x, y + 1, shade);
                dab(15 - x, y + 2, glow);
            }
            Self::Ember(beat) => {
                let i = usize::from(beat);
                let x = [13, 14, 13][i];
                let y = 9 - i * 4;
                dab(x, y, [255, 227, 125]);
                dab(x, y + 1, [245, 107, 47]);
                dab(15 - x, y + 3, [245, 157, 50]);
            }
        }
    }
}
