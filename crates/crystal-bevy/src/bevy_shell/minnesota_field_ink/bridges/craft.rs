//! Original pixel material drawings for two authenticated native bridges.
//! Coordinates are source-world pixels, not screen/camera phase. Both
//! functions paint only existing opaque bridge-layer pixels.
/// Route 5's original short open road bridge is a native speckled
/// compacted deck and a single 8px iron rail on each bank. Frost only
/// the observed raw palette; never replace a later artist's distinct ink.
pub(in crate::bevy_shell) fn frost_footbridge(u:i32,v:i32,source:[u8;3],night:bool)->Option<u32> {
    if !(0..96).contains(&u) || !(0..32).contains(&v) {return None;}
    let rail=u<8 || u>=88;
    let day=match (source,night) {
        ([222,255,222]|[231,255,132],false)|([123,115,198],true)=>0xd5e4ef,
        ([173,173,173],false)|([90,90,156],true)=>if rail {0xe6f2f7}else{0xb8cee0},
        ([107,107,107],false)|([57,57,99],true) if rail=>0x778e9d,
        ([57,57,57],false)|([0,0,0],true) if rail=>0x394b59,
        _=>return None,
    };
    Some(day)
}
pub(in crate::bevy_shell) fn valley(u: i32, v: i32, snow: bool) -> u32 {
    let side = u.min(95 - u);
    let left = u < 48;
    let post = v.rem_euclid(24);
    let end = v < 5 || v >= 91;
    // Hewn parapet: dark side wall, recessed balusters, beveled cap and
    // four solid pier blocks along each side; subtle directional lighting.
    if side < 10 {
        if side == 0 {
            return 0x39474b;
        }
        if side == 9 {
            return 0x425156;
        }
        let stone = [0x766e61, 0x958b78, 0xbaad95, 0xd6c9b1];
        let cool = [0x657887, 0x8ca0ae, 0xb5c9d2, 0xe5f0f3];
        let p = if snow { cool } else { stone };
        return if post < 5 || end {
            if side == 1 || post == 4 {
                0x47565d
            } else if side <= 3 {
                p[3]
            } else if side >= 7 {
                p[0]
            } else if post == 0 {
                p[3]
            } else {
                p[2]
            }
        } else if side == 1 || side >= 7 {
            if side == 1 {
                p[2]
            } else if side == 8 {
                p[0]
            } else {
                p[1]
            }
        } else if post % 6 == 2 || post % 6 == 3 {
            if side < 5 { p[2] } else { p[0] }
        } else if left {
            0x52616a
        } else {
            0x43545f
        };
    }
    // Raised coping within the existing no-walk strip; inner edge casts
    // a two-pixel shadow onto the first lane of deck.
    if side < 16 {
        if side == 10 || side == 15 {
            return if snow { 0x728693 } else { 0x7f7464 };
        }
        let cap = if snow { 0xe3f0f5 } else { 0xd6c8aa };
        return if v % 12 == 0 {
            if snow { 0xb2c7d2 } else { 0xad9f85 }
        } else if side == 11 {
            if snow { 0xf1f8fa } else { 0xf0e5cd }
        } else {
            cap
        };
    }
    if side < 18 {
        return if snow { 0x8ea6b8 } else { 0x988b76 };
    }
    if side == 18 {
        return if snow { 0xb8cdd8 } else { 0xb4a58c };
    }
    // Three-course dressed limestone blocks with hairline mortar, narrow
    // carved bevel, four-toned individual stone and restrained chip marks.
    let course = v / 12;
    let column = (u + (course % 2) * 9) / 18;
    let sx = (u + (course % 2) * 9).rem_euclid(18);
    let sy = v.rem_euclid(12);
    let variant = (column * 5 + course * 7).rem_euclid(4) as usize;
    let grain = (u * 19 + v * 13 + column * 11 + course * 17).rem_euclid(53);
    let base = [0xc2b69e, 0xd1c4ab, 0xcbc0a9, 0xbeb39f][variant];
    let frost = [0xdceaf0, 0xd4e4eb, 0xe0edf1, 0xcddfe7][variant];
    // Exposed grey limestone peeks through packed central snow; more
    // frost hugs the edges and individual left/right parapets.
    let worn = ((u - 41) * (u - 41) * 3 + (v - 36) * (v - 36)) < 260
        || ((u - 60) * (u - 60) * 4 + (v - 71) * (v - 71)) < 166;
    let packed = snow && (side < 25 || !worn);
    if end {
        return if v == 0 || v == 95 {
            if snow { 0x7f96a7 } else { 0x796f61 }
        } else if v == 2 || v == 93 {
            if snow { 0xe8f3f7 } else { 0xe4dac2 }
        } else if snow {
            0xc1d4df
        } else {
            0xb3a58b
        };
    }
    if sx == 0 || sy == 0 {
        if snow { 0xaabfcc } else { 0x928674 }
    } else if sx == 1 || sy == 1 {
        if packed {
            0xe8f3f7
        } else if snow {
            0xd4e2e7
        } else {
            0xe4dac2
        }
    } else if sx == 17 || sy == 11 {
        if snow { 0xbdced7 } else { 0xa99a81 }
    } else if grain == 0 || (grain == 1 && sx > 4 && sx < 15) {
        if packed {
            0xc1d5df
        } else if snow {
            0xafc2ce
        } else {
            0xb3a58e
        }
    } else if packed {
        frost
    } else if snow {
        0xb8cad4
    } else {
        base
    }
}

/// Original longitudinal crossing model, always in local bridge coordinates.
/// Each 8px plank has its own quiet grain and two iron studs. Snow gathers
/// on the rails and plank shoulders, leaving real timber running surfaces.
pub(in crate::bevy_shell) fn prairie(u: i32, v: i32, snow: bool) -> u32 {
    let near = v >= 16;
    let edge = v.min(31 - v);
    let board = u.div_euclid(8);
    let seam = u.rem_euclid(8);
    let post = u.rem_euclid(32);
    let grain = (u * 3 + v * 17 + board * 13).rem_euclid(37);
    if edge < 6 {
        // Continuous beam, cap, three-dimensional posts, iron nail heads.
        if edge == 0 {
            return 0x3b4244;
        }
        if edge == 5 {
            return if snow { 0x74929e } else { 0x61482e };
        }
        if post < 5 {
            return if edge == 1 || post == 0 {
                if snow { 0xe8f3f7 } else { 0xe3b87d }
            } else if post == 4 {
                0x59483d
            } else if edge == 4 {
                0x7b6652
            } else if snow {
                0xbbcdd5
            } else {
                0xa96c39
            };
        }
        return if edge == 1 {
            if snow { 0xf0f7f9 } else { 0xe8bc7b }
        } else if edge == 2 {
            if snow { 0xd1e3ea } else { 0xb57b48 }
        } else if edge == 3 {
            if near { 0x79604c } else { 0x8f7355 }
        } else {
            if snow { 0x9db2be } else { 0x9e6d41 }
        };
    }
    if edge == 6 {
        return if snow { 0xa6bac4 } else { 0x8e6443 };
    }
    if seam == 0 {
        return if snow { 0x8296a3 } else { 0x79522f };
    }
    if seam == 1 {
        return if snow { 0xe8f3f7 } else { 0xe9af69 };
    }
    // Small non-repeating wear runs across *multiple* planks, not
    // one identical keyboard-key snow patch per board. The narrow
    // crossing continues the same phase after x=32.
    let scuffs = [(40, 17, 19, 4), (125, 13, 17, 4), (208, 18, 22, 3)];
    let exposed = scuffs.into_iter().any(|(cx, cy, rx, ry)| {
        let dx = u - cx;
        let dy = v - cy;
        dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry
    });
    let nail = (v == 9 + (board % 3 == 1) as i32 || v == 22 - (board % 4 == 2) as i32)
        && seam == 5 + (board % 3 == 2) as i32;
    if nail && (!snow || exposed) && board % 5 != 3 {
        return 0x5c6163;
    }
    if nail && snow && board % 7 == 2 {
        return 0xb2c8d3;
    }
    if seam == 7 {
        return if snow { 0xa9bfcb } else { 0xa87a45 };
    }
    let snow_drift = snow && (edge < 10 || !exposed);
    if snow_drift {
        if grain == 0 {
            return 0xb2c8d3;
        }
        return [0xdceaf0, 0xd4e4eb, 0xe0edf1, 0xcddfe7][board.rem_euclid(4) as usize];
    }
    if snow {
        return if grain < 2 {
            0x827d73
        } else {
            [0xa89b86, 0xb7a88e, 0xa59b8b][board.rem_euclid(3) as usize]
        };
    }
    if grain < 2 {
        0xad7041
    } else {
        [0xc69439, 0xd1a262, 0xc08d55, 0xb98347][board.rem_euclid(4) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn craft_is_world_phased_and_distinguishes_rails_deck_and_snow() {
        // Outer shadow, pier cap, recessed baluster, inner coping and
        // walking tread have distinct, intentional material boundaries.
        for snow in [false, true] {
            assert_ne!(valley(0, 13, snow), valley(2, 13, snow));
            assert_ne!(valley(3, 2, snow), valley(3, 8, snow));
            assert_ne!(valley(11, 13, snow), valley(16, 13, snow));
            assert_ne!(valley(27, 14, snow), valley(28, 14, snow));
            assert_ne!(prairie(13, 0, snow), prairie(13, 1, snow));
            assert_ne!(prairie(0, 3, snow), prairie(7, 3, snow));
            assert_ne!(prairie(0, 9, snow), prairie(1, 9, snow));
        }
        assert_ne!(valley(11, 13, false), valley(11, 13, true));
        assert_ne!(prairie(13, 1, false), prairie(13, 1, true));
        // Compare the independent narrow-map halves to their common
        // continuous source-coordinate span, including the join's post.
        let line = |x| (0..32).map(|y| prairie(x, y, true)).collect::<Vec<_>>();
        assert_ne!(line(36), line(4), "snow wear phase must not reset at seam");
        assert_ne!(line(31), line(32));
    }
}

#[cfg(test)]
mod frost_footbridge_tests {
    use super::*;
    #[test] fn native_short_bridge_frost_keeps_unknown_art_and_outside_extent() {
        for (base,fleck,rail,deep,night) in [([222,255,222],[173,173,173],[107,107,107],[57,57,57],false),([123,115,198],[90,90,156],[57,57,99],[0,0,0],true)] {
            assert_eq!(frost_footbridge(35,15,base,night),Some(0xd5e4ef));
            assert_eq!(frost_footbridge(35,15,fleck,night),Some(0xb8cee0));
            assert_eq!(frost_footbridge(3,15,fleck,night),Some(0xe6f2f7));
            assert_eq!(frost_footbridge(92,15,rail,night),Some(0x778e9d));
            assert_eq!(frost_footbridge(3,15,deep,night),Some(0x394b59));
            assert!(frost_footbridge(40,15,rail,night).is_none());
            assert!(frost_footbridge(40,15,[55,100,200],night).is_none());
            assert!(frost_footbridge(96,15,base,night).is_none());
            assert!(frost_footbridge(15,32,base,night).is_none());
        }
    }
}
