//! Plank directions and winter tread for Mankato's timber walks.

/// Whether the boards at this movement square run east to west.
/// The west bypass turns at the canoe shop step, two squares south
/// of the promenade on the opposite side of the building.
pub fn east_west_planks(x: i32, y: i32) -> bool {
    matches!((x, y), (26..=27, 28..=31) | (30..=31, 24..=27) | (42..=43, 22..=29))
}

/// Returns the winter palette index at the source pixel and edge distance.
pub fn winter_ink(u: i32, v: i32, edge: i32) -> u8 {
    let (along, across) = if east_west_planks(u.div_euclid(16), v.div_euclid(16)) {
        (u, v)
    } else {
        (v, u)
    };
    let course = across.div_euclid(8);
    let joint = across.rem_euclid(8);
    let grain = (along + course * 13).rem_euclid(29);
    // Actual existing north landing, lower west/east boardwalks and
    // southern promenade. Coordinates are map pixels, fixed across camera.
    // The compacted foot track follows the actual walkway around each
    // pond instead of isolated elliptical holes. The exposed wood widens
    // at corners and narrows into snow-covered stretches, with short
    // interruptions where sheltered sections retain a layer of powder.
    let worn = |a: i32, c: i32, start: i32, end: i32, centre: i32, seed: i32| {
        if a < start || a >= end {
            return false;
        }
        let taper = (a - start).min(end - 1 - a).div_euclid(3).min(7);
        let wiggle = (a.div_euclid(19) + seed).rem_euclid(3) - 1;
        let width = (3 + (a.div_euclid(11) + seed * 3).rem_euclid(5)).min(taper);
        let gap = (a.div_euclid(12) + seed).rem_euclid(8) == 3;
        width > 0 && !gap && (c - centre - wiggle).abs() < width
    };
    let exposed = (v >= 192 && v < 224 && worn(u, v, 580, 636, 207, 1))
        || (u >= 480 && u < 512 && worn(v, u, 386, 447, 495, 2))
        || (u >= 672 && u < 704 && worn(v, u, 354, 506, 687, 3))
        || (v >= 480 && v < 512 && worn(u, v, 515, 669, 495, 4))
        || (u >= 480 && u < 512 && worn(v, u, 513, 544, 496, 5))
        || (u >= 416 && u < 448 && worn(v, u, 463, 522, 431, 6));
    if edge < 2 {
        return 0;
    }
    if exposed {
        if joint == 0 || (joint == 7 && grain < 4) {
            return 3;
        }
        if (joint == 1 && grain < 4) || (grain == 0 && joint > 3) {
            return 1;
        }
        return 2;
    }
    // The light seam reads as a shallow filled wood joint, not a raised
    // obstruction. Exposed nail heads are rare beneath continuous cover.
    let drift = (along.div_euclid(17) * 3 + course.div_euclid(3) * 5).rem_euclid(7);
    if edge < 4 {
        return 0;
    }
    if joint == 0 && drift < 5 {
        return 1;
    }
    if joint == 1 && drift < 2 {
        return 1;
    }
    if grain == 0 && joint == 5 && course % 4 == 1 && drift == 0 {
        return 3;
    }
    if drift < 2 && joint >= 3 && joint <= 5 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn west_walk_before_south_pond_has_intermittent_exposed_timber() {
        let mut count = [0; 4];
        let mut exposed_rows = 0;
        let mut snowy_rows = 0;
        for v in 384..480 {
            let mut exposed = 0;
            for u in 480..512 {
                let edge = (u - 480).min(511 - u);
                let i = winter_ink(u, v, edge) as usize;
                count[i] += 1;
                exposed += usize::from(i == 2 || i == 3);
            }
            exposed_rows += usize::from(exposed > 0);
            snowy_rows += usize::from(exposed == 0);
        }
        assert!(count[0] + count[1] > 2500);
        assert!(count[2] > 100 && count[3] > 10);
        assert!(exposed_rows > 20 && snowy_rows > 20);
        assert!((384..480).all(|v| winter_ink(480, v, 0) == 0));
    }
    #[test]
    fn west_bypass_has_sparse_worn_tread_and_snowy_edges() {
        let mut count = [0; 4];
        let mut exposed_rows = 0;
        let mut snowy_rows = 0;
        for v in 448..544 {
            let mut exposed = 0;
            for u in 416..448 {
                let edge = (u - 416).min(447 - u);
                let ink = winter_ink(u, v, edge) as usize;
                count[ink] += 1;
                exposed += usize::from(ink == 2 || ink == 3);
            }
            exposed_rows += usize::from(exposed > 0);
            snowy_rows += usize::from(exposed == 0);
        }
        assert!(count[0] + count[1] > 2500);
        assert!(count[2] > 100 && count[3] > 10);
        assert!(exposed_rows > 20 && snowy_rows > 20);
        assert!((448..544).all(|v| winter_ink(416, v, 0) == 0));
    }
}
