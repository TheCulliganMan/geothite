//! Two terraces linked by the north road. The lower street follows the
//! south pond, with a plank walk down to the boat shop and a brick shopping row.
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
        (30..=35, 12..=15) => Surface::Campus,
        (20..=41, 22..=23) | (24..=25, 16..=21) | (26..=27, 20..=21) => Surface::Brick,
        (36..=43, 16..=17) | (40..=41, 18..=21) | (42..=45, 18..=19) => Surface::Brick,
        (28..=31, 32..=33)
        | (30..=31, 24..=31)
        | (32..=41, 30..=31)
        | (42..=43, 22..=31)
        | (36..=39, 12..=13) => Surface::Planks,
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
            Self::Campus => court(u - 32 * 16 - 8, v - 14 * 16),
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
                let (along, across) = if v < 30 * 16 && (u < 32 * 16 || u >= 42 * 16) {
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
    let (along,across)=if v<30*16 && (u<32*16 || u>=42*16) {(u,v)}else{(v,u)};
    let course=across.div_euclid(8);
    let joint=across.rem_euclid(8);
    let grain=(along+course*13).rem_euclid(29);
    // Actual existing north landing, lower west/east boardwalks and
    // southern promenade. Coordinates are map pixels, fixed across camera.
    // The compacted foot track follows the actual walkway around each
    // pond instead of isolated elliptical holes. The exposed wood widens
    // at corners and narrows into snow-covered stretches, with short
    // interruptions where sheltered sections retain a layer of powder.
    let worn=|a:i32,c:i32,start:i32,end:i32,centre:i32,seed:i32|{
        if a<start || a>=end {return false;}
        let taper=(a-start).min(end-1-a).div_euclid(3).min(7);
        let wiggle=(a.div_euclid(19)+seed).rem_euclid(3)-1;
        let width=(3+(a.div_euclid(11)+seed*3).rem_euclid(5)).min(taper);
        let gap=(a.div_euclid(12)+seed).rem_euclid(8)==3;
        width>0 && !gap && (c-centre-wiggle).abs()<width
    };
    let exposed=(v>=192 && v<224 && worn(u,v,580,636,207,1))
        || (u>=480 && u<512 && worn(v,u,386,447,495,2))
        || (u>=672 && u<704 && worn(v,u,354,506,687,3))
        || (v>=480 && v<512 && worn(u,v,515,669,495,4))
        || (u>=480 && u<512 && worn(v,u,513,544,496,5));
    if edge<2 { return 0; }
    if exposed {
        if joint==0 || (joint==7 && grain<4) {return 3;}
        if (joint==1 && grain<4) || (grain==0 && joint>3) {return 1;}
        return 2;
    }
    // The light seam reads as a shallow filled wood joint, not a raised
    // obstruction. Exposed nail heads are rare beneath continuous cover.
    let drift=(along.div_euclid(17)*3+course.div_euclid(3)*5).rem_euclid(7);
    if edge<4 {return 0;}
    if joint==0 && drift<5 {return 1;}
    if joint==1 && drift<2 {return 1;}
    if grain==0 && joint==5 && course%4==1 && drift==0 {return 3;}
    if drift<2 && joint>=3 && joint<=5 {1}else{0}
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
