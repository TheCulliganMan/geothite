//! Exact source-map Fair district surfaces; shared by Classic and dimensional
//! ground so a paved venue never becomes bare sand in the other presentation.
//! Coordinates are native 16px walking squares, not 32px metatile addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paving {
    Avenue,
    Walk,
    Midway,
    Food,
    Stock,
    Court,
    Ring,
}

pub fn paving(x: i32, y: i32, block: u16) -> Option<Paving> {
    use Paving::*;
    if !matches!(block, 1 | 2 | 0x71) {
        return None;
    }
    // Gate 5's main axis and its branch to Grandstand use one continuous
    // brick surface. A few widened intersections lead to the other districts.
    if block == 0x71
        || (48..=51).contains(&x) && (11..=65).contains(&y)
        || (18..=51).contains(&x) && (33..=35).contains(&y)
        || (48..=95).contains(&x) && (63..=65).contains(&y)
        || (10..=23).contains(&x) && (18..=19).contains(&y)
        || (19..=21).contains(&x) && (18..=35).contains(&y)
    {
        return Some(Avenue);
    }
    // Flat chalk-and-sawdust ring inside the existing exhibition railings.
    if (25..=38).contains(&x) && (47..=57).contains(&y) {
        return Some(Ring);
    }
    // The open north lane is now a single crop-art court, not scattered
    // meadow between unrelated stalls. The pictures themselves are flat
    // floor mosaics, while their judge remains at the actual north stand.
    if (19..=44).contains(&x) && (2..=7).contains(&y) {
        return Some(Court);
    }
    // Lay out the actual wheel queue and the picnic court as continuous
    // walkable festival grounds; unrelated gardens and encounter lawns stay.
    if (4..=9).contains(&x) && (14..=20).contains(&y) {
        return Some(Midway);
    }
    if (53..=77).contains(&x) && (27..=34).contains(&y) {
        return Some(Food);
    }
    // These plazas have a purpose: arrival and information at Gate 5, the
    // prize line in the southwest, and an open practice area by the barn.
    if (82..=93).contains(&x) && (64..=69).contains(&y)
        || (17..=32).contains(&x) && (63..=69).contains(&y)
    {
        return Some(Court);
    }
    if (4..=22).contains(&x) && (50..=57).contains(&y) {
        return Some(Stock);
    }
    // Continuous pedestrian strips across the actual market and midway aisles.
    // Only authenticated existing FLOOR art candidates entered above qualify.
    if (54..=89).contains(&x) && (18..=19).contains(&y) {
        return Some(Food);
    }
    if (4..=39).contains(&x) && (29..=30).contains(&y) {
        return Some(Midway);
    }
    // Keep the native short meadow, flowers and encounter grass between
    // avenues. Only the old sand paths receive a district material.
    if block == 2 {
        return None;
    }
    // Deliberately limit hard plazas to the actual aisles connecting vendor
    // rows. The quieter in-between spaces remain ordinary fairground grass
    // or the installed earth, rather than wall-to-wall checkerboard.
    match (x, y) {
        (4..=39, 14..=26) | (4..=39, 29..=30) => Some(Midway),
        (18..=43, 8..=11) | (52..=89, 12..=15) | (52..=89, 23..=26) | (54..=87, 40..=43) => {
            Some(Food)
        }
        (4..=21, 44..=63) | (70..=89, 46..=61) => Some(Stock),
        (35..=69, 55..=57) | (35..=69, 62..=63) => Some(Court),
        (22..=24, 18..=45)
        | (50..=51, 10..=64)
        | (54..=89, 18..=19)
        | (12..=39, 43..=43)
        | (70..=71, 35..=61) => Some(Walk),
        _ => None,
    }
}

// Permanent painted wayfinding on actual, standable paths. These little
// event districts keep the route from Gate 5 legible without a thicket of
// direction boards or artificial barriers in the busiest aisle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Waymark {
    pub label: &'static str,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub arrow: char,
    pub colors: [[u8; 3]; 4],
}

pub const WAY_BLUE: [[u8; 3]; 4] = [
    [253, 239, 190],
    [124, 181, 198],
    [50, 104, 154],
    [43, 46, 74],
];
pub const WAY_RED: [[u8; 3]; 4] = [[253, 236, 190], [236, 143, 96], [167, 72, 64], [82, 48, 63]];
pub const WAY_GREEN: [[u8; 3]; 4] = [
    [251, 239, 193],
    [160, 194, 120],
    [54, 124, 92],
    [42, 70, 66],
];
pub const WAY_GOLD: [[u8; 3]; 4] = [
    [252, 243, 198],
    [235, 183, 86],
    [170, 105, 55],
    [97, 57, 42],
];
pub const WAYMARKS: [Waymark; 7] = [
    // Actual Gate 5 arrival, then the avenue's southern corner and T.
    Waymark {
        label: "FAIR",
        x: 90,
        y: 64,
        w: 4,
        h: 2,
        arrow: '<',
        colors: WAY_BLUE,
    },
    Waymark {
        label: "NORTH",
        x: 48,
        y: 64,
        w: 4,
        h: 2,
        arrow: '^',
        colors: WAY_BLUE,
    },
    Waymark {
        label: "MIDWAY",
        x: 48,
        y: 34,
        w: 4,
        h: 2,
        arrow: '<',
        colors: WAY_RED,
    },
    // The three truly playable attractions have matching painted queue
    // entrances, not fictional rides that the game does not support.
    Waymark {
        label: "WHEEL",
        x: 4,
        y: 14,
        w: 6,
        h: 2,
        arrow: '^',
        colors: WAY_RED,
    },
    Waymark {
        label: "CORN ROAST",
        x: 56,
        y: 12,
        w: 8,
        h: 2,
        arrow: '^',
        colors: WAY_GOLD,
    },
    Waymark {
        label: "HAY SLIDE",
        x: 6,
        y: 52,
        w: 8,
        h: 2,
        arrow: '^',
        colors: WAY_GREEN,
    },
    Waymark {
        label: "RIBBONS",
        x: 20,
        y: 66,
        w: 6,
        h: 2,
        arrow: '^',
        colors: WAY_BLUE,
    },
];

pub fn waymark(x: i32, y: i32) -> Option<Waymark> {
    WAYMARKS
        .into_iter()
        .find(|m| (m.x..m.x + m.w).contains(&x) && (m.y..m.y + m.h).contains(&y))
}

/// Complete native floor glyph receipt for the seven printed directions.
/// Source 624 map: all 80 movement squares are FLOOR in the actual bank.
/// A changed block, glyph, map phase or attached neighbor cannot gain ownership.
pub fn waymark_receipt(
    [x, z]: [i32; 2],
    block: u16,
    glyph: u16,
    phase: [u8; 2],
) -> Option<Waymark> {
    if phase != [x.rem_euclid(4) as u8, z.rem_euclid(4) as u8] {
        return None;
    }
    let m = waymark(x.div_euclid(2), z.div_euclid(2))?;
    let expected = match m.label {
        "FAIR" | "NORTH" => 0x71,
        "MIDWAY" if x < 50 * 2 => 0x71,
        "WHEEL" => 2,
        _ => 1,
    };
    let expected_glyph = match expected {
        0x71 => 0x3c,
        2 => 5,
        _ => 6,
    };
    (block == expected && glyph == expected_glyph).then_some(m)
}

/// The floor-paint overlays in Classic take priority over ordinary pavement.
/// These named ranges identify the same live wayfinding, crop art, and
/// flower bed footprints, so an optional renderer won't pave them over.
pub fn preserve_special(x: i32, y: i32) -> bool {
    let rect = |l: i32, t: i32, w: i32, h: i32| (l..l + w).contains(&x) && (t..t + h).contains(&y);
    waymark(x, y).is_some()
        || [
            (23, 2, 8, 4),
            (35, 2, 8, 4),
            (52, 47, 4, 5),
            (59, 47, 4, 5),
            (66, 47, 4, 5),
        ]
        .into_iter()
        .any(|(l, t, w, h)| rect(l, t, w, h))
}

/// Native painted (not collision-bearing) spectator or queue strips.
pub fn queue(x: i32, y: i32) -> Option<[i32; 5]> {
    [(57, 14, 6, 5, 0), (60, 30, 10, 2, 1), (4, 18, 6, 2, 2)]
        .into_iter()
        .find(|&(l, t, w, h, _)| (l..l + w).contains(&x) && (t..t + h).contains(&y))
        .map(|(l, t, w, h, id)| [l, t, w, h, id])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_food_court_keeps_both_native_floor_blocks_but_not_flowers() {
        assert_eq!(paving(58, 24, 1), Some(Paving::Food));
        assert_eq!(paving(57, 28, 2), Some(Paving::Food));
        assert_eq!(paving(58, 24, 4), None);
        assert_eq!(paving(80, 18, 2), Some(Paving::Food));
        assert_eq!(paving(80, 17, 2), None);
        assert_eq!(paving(49, 22, 2), Some(Paving::Avenue));
        assert!(preserve_special(53, 49));
        assert_eq!(queue(61, 30), Some([60, 30, 10, 2, 1]));
    }
}
