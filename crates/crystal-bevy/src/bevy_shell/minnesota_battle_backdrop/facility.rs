//! Native 160x144 battle scenery for authored non-Gym Minnesota facilities.
//! Only exact installed room IDs opt in. The actual battle VM, HUD and
//! overworld tiles remain untouched; visual floor contact shares the two
//! classic sprite baselines instead of creating another generic arena.
use super::{HEIGHT, Ink, Scene, WIDTH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Venue {
    Organ,
    Gallery,
    Attic,
    Freight,
    Transfer,
    Archive,
    Machinery,
    Dispatch,
    Relay,
    Studio,
    Transmitter,
    Landing,
    Reservoir,
    Crossing,
    Intake,
    Pulse,
    Cleanroom,
}
impl Venue {
    fn at(map: &str) -> Option<Self> {
        Some(match map {
            "MnDuluthManorHall" => Self::Organ,
            "MnDuluthManorGallery" => Self::Gallery,
            "MnDuluthManorAttic" => Self::Attic,
            "MnIceCargoBasement" | "MnDepotSorting" | "MnDepotYard" => Self::Freight,
            "MnIceTransfer" | "MnDepotExchange" => Self::Transfer,
            "MnIceRecords" | "MnDepotVault" => Self::Archive,
            "MnIceMaintenance" => Self::Machinery,
            "MnIceOperations" | "MnStPaulUnionDepot" => Self::Dispatch,
            "MnIceRelayFloor" | "MnDepotRings" | "MnDepotUplink" | "MnIceLineRoom" => Self::Relay,
            "MnIceStudio" => Self::Studio,
            "MnIceTransmitter" => Self::Transmitter,
            "MnBoundaryLanding" => Self::Landing,
            "MnBoundaryReservoir" => Self::Reservoir,
            "MnBoundaryCrossing" => Self::Crossing,
            "MnBoundaryIntake" => Self::Intake,
            "MnMinneapolisPulseLab" => Self::Pulse,
            "MnMinneapolisDeviceWorks" => Self::Cleanroom,
            _ => return None,
        })
    }
}
pub(super) fn recognizes(map: &str) -> bool {
    Venue::at(map).is_some()
}
#[derive(Clone, Copy)]
enum Ground {
    Parquet,
    Attic,
    Freight,
    Steel,
    Wet,
    Clinic,
}

pub(super) fn paint(s: &mut Scene, map: &str, doubles: bool) -> bool {
    let Some(venue) = Venue::at(map) else {
        return false;
    };
    let ground = match venue {
        Venue::Organ | Venue::Gallery => {
            manor(s, venue);
            Ground::Parquet
        }
        Venue::Attic => {
            manor(s, venue);
            Ground::Attic
        }
        Venue::Freight => {
            freight(s);
            Ground::Freight
        }
        Venue::Transfer => {
            transfer(s);
            Ground::Steel
        }
        Venue::Archive => {
            archive(s);
            Ground::Steel
        }
        Venue::Machinery => {
            machinery(s);
            Ground::Steel
        }
        Venue::Dispatch => {
            dispatch(s);
            Ground::Freight
        }
        Venue::Relay | Venue::Transmitter => {
            signal(s, venue);
            Ground::Steel
        }
        Venue::Studio => {
            studio(s);
            Ground::Parquet
        }
        Venue::Landing | Venue::Reservoir | Venue::Crossing | Venue::Intake => {
            hydraulic(s, venue);
            Ground::Wet
        }
        Venue::Pulse | Venue::Cleanroom => {
            medical(s, venue);
            Ground::Clinic
        }
    };
    ground.paint(s, venue, doubles);
    true
}

impl Ground {
    fn paint(self, s: &mut Scene, venue: Venue, doubles: bool) {
        let (bed, seam, shine, shadow) = match self {
            Self::Parquet => (0x876254, 0x513d43, 0xb78b68, 0x583e45),
            Self::Attic => (0x66505b, 0x3d3549, 0x967b79, 0x403541),
            Self::Freight => (0x78818b, 0x4c5664, 0xa7a99b, 0x3b4653),
            Self::Steel => (0x6b8595, 0x3d566d, 0x9cb2bb, 0x3c5468),
            Self::Wet => (0x657e81, 0x3b5966, 0x9eb5ac, 0x36565e),
            Self::Clinic => (0xafd0cc, 0x789a9f, 0xdaf0df, 0x74928d),
        };
        s.band(44, HEIGHT - 44, bed);
        // Perspective, not a uniformly tiled gym floor: different native
        // materials have their own low-frequency engineering/joinery seams.
        match self {
            Self::Parquet | Self::Attic => {
                for (row, y) in [44, 49, 56, 65, 76, 89, 106, 127].into_iter().enumerate() {
                    s.band(y, 1, seam);
                    s.band(y + 1, 1, shine);
                    let next = [49, 56, 65, 76, 89, 106, 127, 144][row];
                    let spacing = 15 + (y - 44) / 2;
                    for c in -8..=8 {
                        let x = 80 + c * spacing + (row as i32 % 2) * spacing / 2;
                        s.post(x, y + 2, 1, next - y - 2, seam);
                    }
                }
                if venue == Venue::Organ || venue == Venue::Gallery {
                    // Continuous deep-red runner in front of the old
                    // organ and portrait gallery, faded wool weave.
                    for y in 44..HEIGHT {
                        let r = 10 + (y - 44) / 5;
                        s.span(80 - r, y, 2 * r + 1, 0x68404f);
                        s.span(80 - r + 2, y, 2 * r - 3, 0x92535b);
                        s.span(80 - r + 4, y, 1, 0xc48c71);
                        s.span(80 + r - 4, y, 1, 0xc48c71);
                        if y % 9 < 2 {
                            s.span(79 - r / 2, y, r, 0x86515b);
                        }
                    }
                }
            }
            Self::Freight => {
                // Two true receding rail curves with sleepers and silver
                // heads. Dry concrete remains under the combatants.
                for y in 44..HEIGHT {
                    let d = y - 44;
                    let x = 72 - d / 3;
                    s.span(x, y, 2, 0x344857);
                    s.span(x + 1, y, 1, 0xb9c7c5);
                    s.span(x + 12 + d / 3, y, 2, 0x344857);
                    s.span(x + 13 + d / 3, y, 1, 0xb9c7c5);
                    if d % ((3 + d / 12).max(1)) == 0 {
                        s.span(x - 4, y, 20 + d / 3, 0x60585a);
                    }
                }
                for y in [54, 69, 87, 110, 137] {
                    s.band(y, 1, seam);
                }
                for x in [6, 151] {
                    s.post(x, 45, 2, 99, 0xd6b267);
                }
            }
            Self::Steel => {
                for (row, y) in [44, 50, 58, 68, 81, 97, 116, 139].into_iter().enumerate() {
                    s.band(y, 1, seam);
                    s.band(y + 1, 1, shine);
                    let gap = 17 + (y - 44) / 3;
                    let next = [50, 58, 68, 81, 97, 116, 139, 144][row];
                    for c in -6..=6 {
                        let x = 80 + c * gap + (row as i32 % 2) * gap / 2;
                        s.post(x, y + 2, 1, next - y - 2, seam);
                    }
                }
                // The installed floors have specific purposes, so even
                // the exposed lower scene changes with the actual room.
                for y in 45..HEIGHT {
                    let d = y - 45;
                    match venue {
                        Venue::Transfer => {
                            let r = 8 + d / 6;
                            s.wash(y, 80 - r, r * 2, 0x367f8a, 11);
                            s.span(80 - r, y, 1, 0x90d4d0);
                            s.span(80 + r, y, 1, 0x90d4d0);
                            if d % 14 == 0 {
                                s.span(78, y, 5, 0xc8e5d8);
                            }
                        }
                        Venue::Archive => {
                            // File-room aisle and brass shelf guides.
                            for x in [18 - d / 15, 141 + d / 15] {
                                s.span(x, y, 1, 0xc6ad78);
                            }
                        }
                        Venue::Machinery => {
                            let x = 51 - d / 7;
                            for x in [x, 160 - x] {
                                s.span(x, y, 3, 0x344a61);
                                if d % 5 < 2 {
                                    s.span(x + 3, y, 2, 0xd0b16b);
                                }
                            }
                        }
                        _ => {
                            let x = 80 - d / 7;
                            s.span(x, y, 2, 0x344a61);
                            s.span(x + 3, y, 1, 0x9bb0ae);
                        }
                    }
                }
            }
            Self::Wet => {
                for y in [44, 51, 61, 73, 90, 114, 142] {
                    s.band(y, 1, seam);
                    s.band(y + 1, 1, shine);
                }
                // Damp limestone at the center, true water channels
                // alongside the foreground, not a gym's paint circles.
                for y in 45..HEIGHT {
                    let d = y - 45;
                    let edge = match venue {
                        Venue::Landing => 4 + d / 10,
                        Venue::Reservoir => 9 + d / 7,
                        Venue::Crossing => 14 + d / 5,
                        _ => 3 + d / 13,
                    };
                    s.span(0, y, edge, 0x295669);
                    s.span(WIDTH - edge, y, edge, 0x295669);
                    s.span(edge, y, 1, 0x93c5c6);
                    s.span(WIDTH - edge - 1, y, 1, 0x93c5c6);
                    if (y + s.1 / 2) % 9 == 0 {
                        s.span(1, y, edge - 2, 0x75b3bf);
                        s.span(WIDTH - edge + 1, y, edge - 2, 0x75b3bf);
                    }
                    match venue {
                        Venue::Landing => {
                            if d % 8 < 3 {
                                s.span(edge + 3, y, 3, 0xceaf68);
                                s.span(WIDTH - edge - 6, y, 3, 0xceaf68);
                            }
                        }
                        Venue::Reservoir => {
                            // Actual dockside lumber runs next to the reservoir.
                            s.span(edge + 1, y, 7, 0x92775e);
                            if d % 6 == 0 {
                                s.span(edge + 1, y, 7, 0x5b5757);
                            }
                        }
                        Venue::Crossing => {
                            // Parallel bridge girders frame the two
                            // crossing tributaries and recede in depth.
                            for x in [edge + 2, WIDTH - edge - 4] {
                                s.span(x, y, 2, 0xc4b786);
                                if d % 9 < 2 {
                                    s.span(x - 1, y, 4, 0x5b5b5c);
                                }
                            }
                        }
                        _ => {
                            let x = 80 - d / 12;
                            s.span(x - 3, y, 7, 0x3a5966);
                            if d % 5 == 0 {
                                s.span(x - 3, y, 7, 0x96b2ae);
                            }
                        }
                    }
                    if y % 7 == 0 {
                        s.wash(y, 70 - (y - 45) / 6, 22 + (y - 45) / 4, 0xb4cec4, 7);
                    }
                }
            }
            Self::Clinic => {
                for (i, y) in [44, 51, 60, 72, 87, 105, 128].into_iter().enumerate() {
                    s.band(y, 1, seam);
                    s.band(y + 1, 1, shine);
                    let next = [51, 60, 72, 87, 105, 128, 144][i];
                    let gap = 12 + (y - 44) / 3;
                    for c in -8..=8 {
                        s.post(80 + c * gap, y + 2, 1, next - y - 2, seam);
                    }
                }
                // In-floor teal lane, no painted Pokeball arena.
                for y in 44..HEIGHT {
                    let r = 8 + (y - 44) / 9;
                    s.wash(y, 80 - r, 2 * r, 0x4ba4a0, 8);
                    s.span(80 - r, y, 1, 0x79bcb7);
                }
            }
        }
        let timber = matches!(self, Self::Parquet | Self::Attic);
        for x in s.repeats(64).filter(|x| *x < 10 || *x >= 128) {
            let x = x + 12;
            s.post(x - 4, 0, 9, 46, shadow);
            s.post(x - 2, 0, 4, 44, seam);
            s.post(x - 2, 0, 1, 42, shine);
            for y in [5, 35, 42] {
                s.post(x - 5, y, 11, 3, shadow);
                s.span(x - 4, y, 9, shine);
            }
            if timber {
                s.lantern(x, 20, 0xd38647, 0x34243e);
            } else {
                s.glow(x, 10, 13, shine);
                s.post(x - 6, 8, 13, 4, shadow);
                s.post(x - 5, 9, 11, 2, 0xffefb9);
                for dy in 0..33 {
                    let r = 4 + dy / 3;
                    s.wash(12 + dy, x - r, r * 2, 0xffefbd, 9 - dy / 5);
                }
            }
        }
        s.interior_light(44, if timber { 0x321c38 } else { 0x17263e }, shine);
        let far = if doubles {
            (119, 48, 44)
        } else {
            (124, 54, 36)
        };
        for (x, y, r) in [far, (40, 93, 54)] {
            for dy in -4_i32..=4 {
                let half = r / 3 - dy * dy * r / 192;
                s.wash(
                    y + dy + 1,
                    x - half,
                    half * 2 + 1,
                    shadow,
                    16 - dy.abs() * 2,
                );
            }
        }
    }
}

fn frame(s: &mut Scene, x: i32, y: i32, w: i32, h: i32, outer: Ink, inner: Ink) {
    s.post(x, y, w, h, outer);
    s.post(x + 2, y + 2, w - 4, h - 4, inner);
}
fn panel(s: &mut Scene, x: i32, y: i32, w: i32, h: i32, case: Ink, screen: Ink) {
    s.post(x, y, w, h, case);
    s.post(x + 2, y + 2, w - 4, h - 5, screen);
    s.span(x + 2, y + h - 2, w - 4, 0x92a6a7);
}
fn crate_stack(s: &mut Scene, x: i32, y: i32, w: i32, h: i32) {
    s.post(x, y, w, h, 0x4a4448);
    s.post(x + 1, y + 1, w - 2, h - 2, 0x926b50);
    s.span(x + 1, y + 1, w - 2, 0xc6a175);
    s.post(x + 2, y + 2, 2, h - 4, 0x604b48);
    s.ray((x + 3, y + 2), (x + w - 3, y + h - 3), 0x694f48);
}
fn ship(s: &mut Scene, x: i32, y: i32, w: i32) {
    // Small Lake Superior ore steamer, actual story object silhouette.
    s.span(x - 1, y + 3, w + 2, 0x302e40);
    s.span(x + 1, y + 4, w - 2, 0x9c6154);
    s.span(x + 3, y + 5, w - 6, 0xd7a66f);
    s.post(x + 4, y - 1, 7, 4, 0xbda88d);
    s.post(x + w - 8, y, 4, 3, 0xbda88d);
    s.post(x + 9, y - 4, 3, 6, 0x59434a);
    s.span(x + 8, y - 4, 5, 0xe7c99e);
    s.post(x + 2, y - 4, 1, 7, 0xead8ad);
}
fn manor(s: &mut Scene, venue: Venue) {
    if venue == Venue::Attic {
        s.band(0, 44, 0x3c354d);
        for x in [0, 43, 82, 123, 159] {
            s.ray((80, 0), (x, 42), 0x544253);
            s.ray((81, 0), (x + 1, 42), 0x9d8275);
        }
        for y in [10, 22, 36] {
            s.band(y, 1, 0x5b495c);
        }
        frame(s, 68, 5, 24, 18, 0x786b7d, 0x9cb3c3);
        s.post(79, 7, 2, 14, 0xd6dece);
        s.span(70, 13, 20, 0xd6dece);
        s.wash(23, 50, 62, 0xa6b6c0, 13);
        for (x, y, w, h) in [
            (3, 24, 23, 18),
            (28, 30, 16, 12),
            (121, 25, 26, 17),
            (105, 32, 16, 10),
        ] {
            crate_stack(s, x, y, w, h);
        }
        s.post(60, 34, 40, 4, 0x8b665a);
        s.post(64, 38, 3, 6, 0x543b47);
        s.post(93, 38, 3, 6, 0x543b47);
        ship(s, 69, 28, 23);
        return;
    }
    // Timber panels, dark velvet and small frosted windows; each room has
    // its own actual landmark instead of changing a generic gym palette.
    s.band(0, 44, 0x4a3446);
    for x in s.repeats(24) {
        frame(s, x + 2, 4, 20, 32, 0x745347, 0x563d43);
        s.post(x + 3, 5, 1, 29, 0xb18365);
    }
    s.band(0, 3, 0xbaa078);
    s.band(35, 3, 0x8d6b55);
    s.band(42, 2, 0x362e42);
    for x in [5, 139] {
        frame(s, x, 5, 16, 26, 0xb18b72, 0x566c86);
        s.post(x + 7, 7, 1, 21, 0xc0c8bd);
        s.span(x + 2, 18, 12, 0xaab9b8);
        s.span(x + 4, 10, 3, 0xd9e8e1);
    }
    if venue == Venue::Organ {
        // Actual northwest pipe organ at Aldercrest: narrow pipes,
        // timber case, keys, and one small soft amber lamp per side.
        frame(s, 49, 3, 58, 38, 0x352c3c, 0x6f504d);
        for (j, h) in [12, 18, 24, 29, 24, 18, 12].into_iter().enumerate() {
            let x = 56 + j as i32 * 7;
            s.post(x, 32 - h, 5, h, 0x9a8774);
            s.post(x + 1, 33 - h, 1, h - 1, 0xf2d6a1);
            s.span(x, 32 - h, 5, 0xc0b195);
        }
        s.post(55, 32, 46, 8, 0x392f40);
        s.span(55, 33, 46, 0xe4d6c4);
        for x in (57..101).step_by(3) {
            s.post(x, 33, 1, 3, 0x4b3948);
        }
        for x in [31, 123] {
            s.post(x, 22, 2, 16, 0xa58066);
            s.oval(x + 1, 20, 4, 3, 0xf4ca8b);
        }
    } else {
        // Gallery's conspicuous framed portrait and shore model vessel.
        for x in [28, 55, 109] {
            frame(s, x, 5, 21, 23, 0xbf996d, 0x755765);
            s.oval(x + 10, 14, 4, 5, 0xd4b5a0);
            s.oval(x + 10, 20, 7, 6, 0x4f425a);
        }
        frame(s, 80, 7, 23, 26, 0xa17f68, 0x60798a);
        s.post(79, 36, 26, 4, 0x74514c);
        ship(s, 82, 25, 20);
        s.span(82, 23, 20, 0xb3d3d0);
        s.span(82, 34, 20, 0xb3d3d0);
    }
}
fn rail_wall(s: &mut Scene) {
    s.band(0, 44, 0x35495e);
    for x in s.repeats(29) {
        s.post(x, 1, 5, 42, 0x273b50);
        s.post(x + 1, 2, 2, 40, 0x8f9da3);
        s.ray((x + 5, 5), (x + 24, 21), 0x819298);
        s.span(x + 5, 3, 22, 0xb4a284);
    }
    s.band(36, 3, 0x485968);
    s.band(42, 2, 0xa6977a);
}
fn freight(s: &mut Scene) {
    rail_wall(s);
    for (x, y, w, h) in [
        (2, 19, 27, 23),
        (22, 29, 20, 13),
        (47, 24, 24, 18),
        (113, 20, 25, 22),
        (136, 28, 24, 14),
    ] {
        crate_stack(s, x, y, w, h);
    }
    // Clear overhead cargo rail and yellow trolley.
    s.band(8, 2, 0x9ba6a4);
    s.post(77, 9, 9, 18, 0xe0b453);
    s.oval(81, 28, 3, 3, 0x78574c);
    s.ray((81, 29), (87, 33), 0xc4a376);
}
fn transfer(s: &mut Scene) {
    rail_wall(s);
    // Actual HQ freight/transfer pads and recessed heavy door.
    frame(s, 55, 3, 50, 36, 0x263647, 0x597685);
    s.post(58, 6, 21, 30, 0x7d929a);
    s.post(82, 6, 21, 30, 0x526d80);
    s.post(79, 6, 2, 30, 0xc3d4cf);
    for x in [13, 121] {
        panel(s, x, 14, 25, 23, 0x2c4055, 0x287e88);
        s.span(x + 5, 20, 15, 0x98e0da);
        s.span(x + 7, 25, 11, 0x65b4bc);
        s.post(x + 3, 28, 3, 4, 0xdec276);
        s.span(x + 5, 39, 15, 0x78cdd0);
    }
    for x in [46, 110] {
        s.post(x, 11, 3, 23, 0xdaa961);
    }
}
fn archive(s: &mut Scene) {
    s.band(0, 44, 0x394b55);
    for x in [8, 42, 104, 137] {
        frame(s, x, 2, 23, 39, 0x253a49, 0x69858c);
        for y in [7, 16, 25, 34] {
            s.span(x + 2, y, 19, 0x9eb1af);
            s.span(x + 2, y + 5, 19, 0x394e5b);
            for k in [4, 10, 16] {
                s.post(x + k, y + 1, 4, 4, 0xb0a68b);
                s.span(x + k + 1, y + 1, 2, 0xd6c4a0);
            }
        }
    }
    // Secure central archive cabinet and physical red latch.
    frame(s, 71, 9, 24, 33, 0x28394c, 0x566e80);
    s.post(73, 12, 20, 27, 0x81979d);
    s.post(82, 12, 1, 27, 0x405366);
    s.oval(88, 26, 3, 4, 0xb5936d);
    s.post(88, 24, 1, 4, 0x452e46);
}
fn machinery(s: &mut Scene) {
    rail_wall(s);
    s.band(3, 4, 0x456778);
    s.band(4, 1, 0x9cb9bd);
    for x in [16, 139] {
        s.post(x, 3, 4, 25, 0x8ab3b5);
        s.post(x + 1, 4, 1, 22, 0xcdc8a5);
        s.oval(x + 2, 28, 7, 7, 0x314c61);
        s.oval(x + 2, 28, 5, 5, 0xc0744c);
        for a in [0, 8, 16, 24] {
            let (dx, dy) = Scene::orbit(a, 5);
            s.ray((x + 2, 28), (x + 2 + dx, 28 + dy), 0xf4d59b);
        }
        s.post(x - 1, 34, 6, 8, 0x597b87);
    }
    frame(s, 49, 10, 60, 32, 0x27394e, 0x547585);
    for x in [60, 80, 100] {
        s.oval(x, 24, 7, 7, 0x304a61);
        s.oval(x, 24, 5, 5, 0xa0bdba);
        let (dx, dy) = Scene::orbit(s.1 / 2 + x, 4);
        s.ray((x, 24), (x + dx, 24 + dy), 0x95594d);
        s.span(x - 4, 35, 8, 0xdcb46d);
    }
}
fn dispatch(s: &mut Scene) {
    rail_wall(s);
    frame(s, 47, 3, 66, 18, 0x4a4555, 0x203b57);
    // Timetable panels' rectangular amber dashes, not literal text.
    for y in [8, 12, 16] {
        s.span(52, y, 15, 0xceb97e);
        s.span(72, y, 9, 0x829b9e);
        s.span(87, y, 17, 0xf2d28c);
    }
    for x in [8, 120] {
        frame(s, x, 5, 27, 27, 0xbca78d, 0x6c8791);
        s.post(x + 12, 7, 1, 23, 0xd9d0b5);
    }
    s.post(41, 31, 78, 5, 0x6d5b5b);
    s.post(43, 36, 74, 6, 0x91776b);
    for x in [50, 76, 104] {
        s.post(x, 26, 9, 5, 0x384d60);
        s.span(x + 1, 27, 6, 0x8cc0c0);
    }
}
fn signal(s: &mut Scene, venue: Venue) {
    s.band(0, 44, 0x22344c);
    let blue = if venue == Venue::Transmitter {
        0x4b8aa5
    } else {
        0x315c75
    };
    for x in [3, 27, 112, 136] {
        frame(s, x, 1, 21, 40, 0x192d43, blue);
        for y in [5, 13, 21, 29] {
            s.span(x + 3, y, 14, 0x93acb1);
            s.span(x + 3, y + 2, 14, 0x22394d);
            s.post(
                x + 15,
                y + 1,
                2,
                2,
                if (x + y + s.1) % 7 < 3 {
                    0xe9c66b
                } else {
                    0x62cbae
                },
            );
        }
    }
    panel(s, 54, 3, 52, 28, 0x45536d, 0x203d57);
    if venue == Venue::Transmitter {
        // Bell's tall central transmitter and three visible signal bands.
        for i in 0..3 {
            let y = 10 + i * 7;
            s.span(60, y, 40, 0x48738c);
            let a = (s.1 + i * 5) % 24;
            s.span(61 + a, y, 12, 0x99e0df);
        }
        s.post(76, 0, 8, 7, 0x687f94);
        s.span(71, 2, 18, 0xadc6bf);
    } else {
        for x in 59..100 {
            let v = Scene::orbit(x + s.1, 3).1;
            s.span(x, 17 + v, 1, 0x8bd7d7);
        }
    }
    s.post(51, 34, 58, 6, 0x65889b);
    for x in (55..107).step_by(8) {
        s.span(x, 36, 5, 0xd6c47b);
    }
    for x in [22, 138] {
        s.ray((x, 42), (70 + (x / 40) * 3, 37), 0x75a7b5);
    }
}
fn studio(s: &mut Scene) {
    s.band(0, 44, 0x513d53);
    for x in s.repeats(12) {
        s.post(x + 1, 4, 10, 27, 0x744c5b);
        s.post(x + 3, 5, 2, 24, 0xa77c70);
    }
    frame(s, 53, 5, 54, 22, 0x3d3346, 0x273a51);
    for x in 58..102 {
        let y = 16 + Scene::orbit(x + s.1, 5).1;
        s.span(x, y, 1, 0xf3d98b);
    }
    // Three radio decks on a timber desk, with real faders and mic.
    s.post(31, 30, 99, 4, 0x9a7763);
    s.post(34, 34, 93, 7, 0x614a56);
    for x in [42, 72, 102] {
        frame(s, x, 27, 18, 11, 0x313b50, 0x9c9291);
        s.oval(x + 9, 32, 3, 3, 0x594b59);
        s.span(x + 4, 36, 10, 0xe1c892);
    }
    s.ray((80, 29), (88, 18), 0x9c9d9d);
    s.oval(89, 17, 2, 4, 0x45445b);
}
fn hydraulic(s: &mut Scene, venue: Venue) {
    s.band(0, 44, 0x31434f);
    // Masonry piers along the actual dam caverns; broad rock bands and
    // restrained teal basin light, never an arbitrary ice cave.
    for x in [0, 35, 122, 156] {
        s.post(x, 0, 8, 44, 0x65777b);
        s.post(x + 1, 2, 2, 41, 0xa3ae98);
        for y in [10, 22, 35] {
            s.span(x, y, 8, 0x425660);
        }
    }
    s.band(36, 3, 0x667d7d);
    s.band(42, 2, 0xb4c3ab);
    match venue {
        Venue::Landing => {
            // West sluice and freight gantry.
            frame(s, 48, 10, 65, 28, 0x384a57, 0x245c6c);
            for x in [54, 75, 96] {
                s.post(x, 12, 5, 24, 0x8ca1a3);
                s.span(x - 1, 18, 7, 0xd4be79);
            }
            s.band(5, 3, 0xb4985e);
            s.post(79, 6, 3, 17, 0xc8aa67);
            s.ray((81, 24), (87, 28), 0xd3bd83);
            crate_stack(s, 13, 27, 24, 14);
            crate_stack(s, 129, 28, 24, 14);
        }
        Venue::Reservoir => {
            // Reservoir spillway below the upper catwalk.
            for x in [49, 70, 91] {
                frame(s, x, 7, 19, 31, 0x41505d, 0x245b6b);
                for y in 12..36 {
                    s.span(
                        x + 3,
                        y,
                        13,
                        if (y + s.1) % 7 < 3 {
                            0x91d5d4
                        } else {
                            0x4ea6b5
                        },
                    );
                    s.span(x + 5, y, 2, 0xc7efeb);
                }
            }
            s.band(35, 3, 0xcaad69);
            for x in s.repeats(12) {
                s.post(x, 31, 2, 5, 0xe3c984);
            }
        }
        Venue::Crossing => {
            // Two separate tributary gates, central submerged bridge.
            for x in [42, 102] {
                frame(s, x, 9, 19, 30, 0x4d5c61, 0x327b8b);
                s.post(x + 4, 12, 3, 23, 0x7eaeaf);
                s.post(x + 11, 12, 3, 23, 0x7eaeaf);
                s.span(x + 2, 35, 15, 0xa3d7d4);
            }
            s.post(66, 16, 28, 19, 0x7b8b7e);
            for x in (63..99).step_by(6) {
                s.post(x, 15, 1, 19, 0xc6bc86);
            }
            s.span(63, 16, 36, 0xe3c97d);
            s.span(63, 27, 36, 0xa09371);
        }
        _ => {
            // Intake control desk and physical wheel valves.
            frame(s, 53, 4, 54, 30, 0x293e51, 0x507986);
            for x in [65, 80, 95] {
                s.oval(x, 20, 7, 7, 0x294c5c);
                s.oval(x, 20, 5, 5, 0xc58e5e);
                for a in [0, 8, 16, 24] {
                    let (dx, dy) = Scene::orbit(a, 5);
                    s.ray((x, 20), (x + dx, 20 + dy), 0xf1d89d);
                }
                s.post(x - 2, 29, 4, 6, 0x9ec2b4);
            }
            for x in [19, 139] {
                s.post(x, 3, 6, 32, 0x7ba4a8);
                s.span(x - 2, 32, 10, 0xc6b17e);
            }
            s.band(35, 3, 0x536e78);
        }
    }
}
fn medical(s: &mut Scene, venue: Venue) {
    s.band(0, 44, 0x50777f);
    for x in [0, 137] {
        frame(s, x + 3, 3, 21, 28, 0xd2e4d5, 0x88bfc0);
        s.post(x + 13, 5, 1, 24, 0xeaf1dd);
        s.span(x + 5, 17, 17, 0xeaf1dd);
    }
    s.band(35, 3, 0xbfe1ce);
    s.band(42, 2, 0x77a8a6);
    if venue == Venue::Pulse {
        // Actual Minnesota medical-device lab's ECG and test bench.
        panel(s, 52, 4, 56, 24, 0x374f63, 0x245d68);
        let pulse = [0, 0, 1, -2, -6, 6, 0, 0];
        for x in 58..101 {
            let y = 16 + pulse[((x + s.1) / 2).rem_euclid(8) as usize];
            s.span(x, y, 1, 0xb0f1b2);
        }
        s.post(42, 28, 75, 5, 0x8faeaf);
        s.post(46, 33, 4, 9, 0x58777d);
        s.post(109, 33, 4, 9, 0x58777d);
        s.oval(72, 27, 13, 4, 0xe3edda);
        s.post(99, 24, 12, 4, 0xb8d4c9);
    } else {
        // Device Works assembly and component traceability station.
        frame(s, 49, 3, 62, 24, 0x42727c, 0x9bc6bf);
        for x in [57, 75, 93] {
            s.post(x, 8, 11, 13, 0x648e96);
            s.span(x + 2, 10, 7, 0xe0efd8);
            s.span(x + 3, 16, 5, 0xa1d9bd);
        }
        s.post(42, 29, 76, 5, 0xc5e4d4);
        s.post(45, 34, 4, 8, 0x73979a);
        s.post(111, 34, 4, 8, 0x73979a);
        for x in [52, 68, 84, 100] {
            s.post(x, 25, 8, 4, 0x6c9199);
            s.span(x + 1, 26, 5, 0xf0d5a1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authentic_non_gym_battle_rooms_have_distinct_visible_native_scenery() {
        let maps = [
            "MnDuluthManorHall",
            "MnDuluthManorGallery",
            "MnDuluthManorAttic",
            "MnIceCargoBasement",
            "MnIceTransfer",
            "MnIceRecords",
            "MnIceMaintenance",
            "MnIceOperations",
            "MnIceRelayFloor",
            "MnIceStudio",
            "MnIceTransmitter",
            "MnBoundaryLanding",
            "MnBoundaryReservoir",
            "MnBoundaryCrossing",
            "MnBoundaryIntake",
            "MnMinneapolisPulseLab",
            "MnMinneapolisDeviceWorks",
        ];
        let mut views = Vec::new();
        for map in maps {
            assert!(recognizes(map));
            let mut scene = Scene::new(0);
            assert!(paint(&mut scene, map, false));
            assert!(scene.0.iter().all(|p| p[3] == 255), "{map} must fill LCD");
            // Exposed strips between the upper HUD and two native
            // pictures, including the ground behind their baseline.
            let visible: Vec<_> = scene
                .0
                .as_chunks::<{ WIDTH as usize }>()
                .0
                .iter()
                .enumerate()
                .flat_map(|(y, row)| match y {
                    0..32 => &row[152..],
                    32..48 => &row[..96],
                    _ => &row[64..72],
                })
                .copied()
                .collect();
            assert!(
                views.iter().all(|v| v != &visible),
                "{map} repeats another actual venue"
            );
            views.push(visible);
        }
        for map in [
            "MnRochesterGym",
            "MnLeagueChampion",
            "MnR01Cave1F",
            "UnknownRoom",
        ] {
            assert!(
                !recognizes(map),
                "do not replace established room art: {map}"
            );
        }
    }
}
