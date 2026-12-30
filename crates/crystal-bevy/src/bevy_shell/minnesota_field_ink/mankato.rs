//! Two terraces linked by the north road. The lower street follows the
//! south pond, with a plank walk down to the boat shop and a brick shopping row.
use crystal_core::northstar::mankato_boardwalk;
use crystal_render_api::mankato::{GEODE_CENTER, boardwalk_block, boardwalk_flower, campus_block};

use super::landscape::Light;
use super::{BattleTransitionTile, Palette};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    Limestone,
    Campus,
    Brick,
    Planks,
    Gravel,
}

fn surface(x: i32, y: i32) -> Option<Surface> {
    Some(match (x, y) {
        _ if campus_block(x, y).is_some() => Surface::Campus,
        (20..=41, 22..=23) | (24..=25, 16..=21) | (26..=27, 20..=21) => Surface::Brick,
        (36..=43, 16..=17) | (40..=41, 18..=21) | (42..=45, 18..=19) => Surface::Brick,
        _ if boardwalk_block(x, y).is_some() => Surface::Planks,
        (6..=23, 6..=7)
        | (6..=7, 8..=11)
        | (6..=29, 12..=13)
        | (10..=11, 14..=17)
        | (12..=23, 16..=17)
        | (24..=25, 2..=15)
        | (26..=35, 16..=17)
        | (38..=39, 14..=15) => Surface::Limestone,
        (14..=19, 22..=23)
        | (12..=13, 22..=27)
        | (8..=23, 28..=29)
        | (24..=25, 24..=29)
        | (26..=29, 26..=27) => Surface::Gravel,
        _ => return None,
    })
}

// Some paved blocks still use the meadow glyph in the map atlas.
// Keep the final scenery pass off the stonework and the pond decks.
pub(super) fn paved(x: i32, y: i32) -> bool {
    surface(x, y).is_some()
}

impl Surface {
    fn palette(self) -> Palette {
        match self {
            Self::Limestone => [
                [252, 239, 200],
                [235, 216, 173],
                [208, 182, 143],
                [170, 139, 109],
            ],
            Self::Campus => [
                [255, 238, 193],
                [224, 197, 163],
                [236, 172, 62],
                [105, 74, 137],
            ],
            Self::Brick => [
                [248, 207, 159],
                [234, 178, 132],
                [215, 148, 113],
                [172, 104, 88],
            ],
            Self::Planks => [
                [246, 211, 153],
                [223, 172, 116],
                [193, 132, 87],
                [134, 89, 75],
            ],
            Self::Gravel => [
                [250, 228, 162],
                [235, 207, 145],
                [212, 178, 114],
                [174, 143, 90],
            ],
        }
    }

    fn winter_palette(self) -> Palette {
        // Retain the distinct geode, board joints, grit and brick seams. A
        // brushed road has compressed blue-grey snow; the lip is fresh powder.
        match self {
            Self::Limestone => [[240, 249, 253], [214, 226, 237], [178, 199, 216], [128, 157, 182]],
            Self::Campus => [[228, 240, 249], [190, 207, 224], [198, 162, 95], [89, 95, 137]],
            Self::Brick => [[241, 247, 251], [212, 218, 225], [163, 184, 201], [120, 147, 173]],
            Self::Planks => [[239, 248, 251], [199, 217, 226], [169, 151, 129], [97, 105, 113]],
            Self::Gravel => [[241, 249, 253], [216, 228, 235], [180, 200, 213], [136, 162, 183]],
        }
    }

    fn winter_pixel(self, u: i32, v: i32, edge: i32) -> u8 {
        if self == Self::Campus {
            return self.pixel(u, v, edge);
        }
        if self == Self::Planks {
            return winter_boardwalk(u,v,edge);
        }
        let noise = super::landscape::variation(u.div_euclid(5), v.div_euclid(3));
        // The irregular bank is connected across the 8px glyph boundary,
        // with a soft compressed edge. No painted line across intersections.
        let lip = 1 + (noise % 3) as i32;
        if edge < lip {
            return 0;
        }
        if edge == lip {
            return if noise % 4 == 0 { 2 } else { 0 };
        }
        let old = self.pixel(u, v, edge);
        match self {
            _ if old >= 1 => old.saturating_add(1).min(3),
            _ if (u + v * 7).rem_euclid(43) == 0 => 0,
            _ => 1,
        }
    }

    fn pixel(self, u: i32, v: i32, edge: i32) -> u8 {
        // A narrow flush border turns the corner with each street. Crossing
        // a material boundary stays level, with no shadow resembling a ledge.
        if edge == 0 {
            return 2;
        }
        if edge == 1 {
            return 0;
        }
        match self {
            Self::Campus => court(u - GEODE_CENTER[0], v - GEODE_CENTER[1]),
            Self::Limestone => {
                let joint = (u + (v / 12 % 2) * 12) % 24;
                if v % 12 == 11 || joint == 0 {
                    1
                } else if (u * 5 + v * 17 + (u / 9) * 3) % 89 < 2 {
                    2
                } else {
                    0
                }
            }
            Self::Brick => {
                let row = v / 6;
                let p = u + row % 2 * 6;
                if v % 6 == 5 || p % 12 == 0 {
                    2
                } else if v % 6 == 0 || (p / 12 + row * 5) % 7 == 0 {
                    0
                } else {
                    1
                }
            }
            Self::Planks => {
                let (along, across) = if mankato_boardwalk::east_west_planks(u / 16, v / 16) {
                    (u, v)
                } else {
                    (v, u)
                };
                match (along % 32, across % 8) {
                    (_, 0) => 3,
                    (3 | 28, 3 | 4) => 3,
                    (_, 1) => 0,
                    _ if (along + across * 5) % 19 < 4 => 2,
                    _ => 1,
                }
            }
            Self::Gravel => match (u * 13 + v * 47 + (v / 7) * 7) % 97 {
                0..=3 => 2,
                4..=12 => 1,
                _ => 0,
            },
        }
    }
}

/// A plowed, snow-banked timber path rather than pale roof-like stripes.
/// Keep the original board orientation through the pond's ninety-degree
/// turns. The long, irregular exposed scuffs are in existing walked lanes,
/// and snow fills most joints rather than repeating a thawed patch per plank.
fn winter_boardwalk(u:i32,v:i32,edge:i32)->u8 {
    mankato_boardwalk::winter_ink(u, v, edge)
}

// A split geode, set in the same purple and gold as the field hall pennants.
fn court(x: i32, y: i32) -> u8 {
    let (dx, dy) = (x.abs(), y.abs());
    let radius = dx.max(dy) + dx.min(dy) / 2;
    match radius {
        20..=21 | 16..=17 => 3,
        18..=19 => 2,
        0..=13 if dx > 1 && dx + dy < 15 => {
            if dx + dy > 11 || (x > 0 && y > 0) || (x < 0 && y < 0) {
                3
            } else {
                2
            }
        }
        _ => u8::from(dx % 16 == 8 || dy % 16 == 8),
    }
}

pub(super) fn draw(
    tile: &mut BattleTransitionTile,
    [tx, ty]: [i32; 2],
    block: u16,
    light: Light,
    snow: bool,
) -> bool {
    // Only full-floor groups. Ledge, signs, pond banks, roofs and thresholds
    // always retain their native collision-specific treatment.
    if !matches!(block, 0x01 | 0x02 | 0x04 | 0x71 | 0xfe | 0xff) {
        return false;
    }
    let (x, y) = (tx.div_euclid(2), ty.div_euclid(2));
    let Some(paving) = surface(x, y) else {
        return false;
    };
    let borders = [
        surface(x - 1, y).is_none(),
        surface(x + 1, y).is_none(),
        surface(x, y - 1).is_none(),
        surface(x, y + 1).is_none(),
    ];
    tile.palette = light.illuminate(if snow { paving.winter_palette() } else { paving.palette() });
    if !snow && paving == Surface::Campus && matches!(light, Light::Night) {
        tile.palette[2] = [241, 187, 95];
    }
    let planter = block == 4 && boardwalk_flower([tx, ty]);
    for (i, index) in tile.indices.iter_mut().enumerate() {
        let u = tx * 8 + i as i32 % 8;
        let v = ty * 8 + i as i32 / 8;
        let edge = [u % 16, 15 - u % 16, v % 16, 15 - v % 16]
            .into_iter()
            .zip(borders)
            .filter_map(|(distance, border)| border.then_some(distance))
            .min()
            .unwrap_or(16);
        *index = if snow { paving.winter_pixel(u, v, edge) } else { paving.pixel(u, v, edge) };
        if planter {
            // A recessed brass rim around the animated flower, with the
            // light edge at the top and snow resting in the recess.
            let dx = 2 * (u % 8) - 7;
            let dy = 2 * (v % 8) - 7;
            *index = match dx * dx + dy * dy {
                0..=18 => if snow { 1 } else { 3 },
                19..=40 if dy < 0 => 0,
                19..=40 => 2,
                _ => *index,
            };
        }
    }
    true
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn winter_boardwalk_has_continuous_snow_and_worn_wood_in_original_lanes() {
        let mut counts=[0usize;4];
        for y in 0..36 {for x in 0..48 {
            if surface(x,y)!=Some(Surface::Planks) {continue;}
            for v in 0..16 {for u in 0..16 {
                let i=winter_boardwalk(x*16+u,y*16+v,16);
                counts[i as usize]+=1;
            }}
        }}
        assert!(counts[0]+counts[1]>12_000,"mostly snow covered walkway");
        assert!(counts[2]>1000 && counts[3]>100,"real exposed wood and dark joints");
        assert_ne!(winter_boardwalk(688,380,16),winter_boardwalk(676,380,16));
        assert_eq!(winter_boardwalk(680,380,0),0,"snow lip remains on edge");
        assert!(surface(35,26).is_none(),"pond itself is not painted");
    }
}
