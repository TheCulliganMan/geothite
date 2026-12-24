//! The five doorways along the Grand Marais waterfront. The classic view
//! sees the full elevation. The mesh borrows the same windows, signs and
//! doors, with the bracket lights and life ring mounted in real relief.

use super::{EAVE, ICE, Ink, Kind, LINE, LIT, PORCH, Plot, SNOW, Sprite, TRIM, WALL, facade_seed};

mod elevations;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Front {
    Station,
    Clinic,
    Market,
    Studio,
    Fish,
}

// Plots have already passed the native door and wall checks. Verify the
// exact address as well as the destination before using a fixed drawing.
pub(super) fn front(plot: Plot) -> Option<Front> {
    if plot.double || plot.height != 8 || plot.full_height != 64 || plot.crop != 0 {
        return None;
    }
    let (front, destination) = match (plot.kind, plot.x, plot.y, plot.width, plot.door) {
        (Kind::Lodge, 8, 8, 12, 40) => (Front::Station, "MN_GRAND_MARAIS_FIELD_STATION"),
        (Kind::Clinic, 28, 12, 8, 24) => (Front::Clinic, "MN_GRAND_MARAIS_POKECENTER"),
        (Kind::Market, 40, 12, 8, 24) => (Front::Market, "MN_GRAND_MARAIS_MART"),
        (Kind::House, 16, 24, 8, 24) => (Front::Studio, "MN_GRAND_MARAIS_ARTIST_HOUSE"),
        (Kind::Harbor, 52, 24, 8, 24) => (Front::Fish, "MN_GRAND_MARAIS_FISHER_HOUSE"),
        _ => return None,
    };
    (plot.seed == facade_seed(destination)).then_some(front)
}

impl Front {
    fn rows(self) -> &'static [&'static str; 64] {
        match self {
            Self::Station => elevations::STATION,
            Self::Clinic => elevations::CLINIC,
            Self::Market => elevations::MARKET,
            Self::Studio => elevations::STUDIO,
            Self::Fish => elevations::FISH,
        }
    }

    pub(super) fn paint(self, sprite: &mut Sprite, fixtures: bool) {
        for (y, row) in self.rows().iter().enumerate() {
            sprite.depth = match y {
                0..=32 => EAVE,
                33..=35 => TRIM,
                36..=53 => WALL,
                _ => PORCH,
            };
            stamp(sprite, 0, y as i32, &[*row]);
        }
        if sprite.snow {
            self.snow_caps(sprite);
        }
        if sprite.night {
            self.sign_light(sprite);
        }
        if fixtures {
            sprite.depth = PORCH;
            let door = sprite.door;
            stamp(sprite, door - 16, 38, LAMP);
            if self == Self::Station {
                stamp(sprite, door + 9, 38, LAMP);
            }
            if self == Self::Fish {
                stamp(sprite, 44, 46, RING);
            }
        }
    }

    // Split the drifts around the flagpole, signs and skylights. The narrow
    // ledges collect just a rim of powder above a blue shadow.
    fn snow_caps(self, sprite: &mut Sprite) {
        sprite.depth = EAVE;
        let ledges: &[(i32, i32, i32)] = match self {
            Self::Station => {
                sprite.drift(13, 14, 34);
                sprite.drift(49, 14, 34);
                &[(13, 21, 16), (65, 21, 16), (3, 31, 27), (50, 31, 43)]
            }
            Self::Clinic => {
                sprite.drift(14, 9, 36);
                &[(34, 17, 8), (46, 17, 8), (5, 26, 11), (36, 26, 23)]
            }
            Self::Market => {
                sprite.drift(33, 29, 23);
                &[(6, 12, 52), (7, 28, 9)]
            }
            Self::Studio => {
                sprite.drift(34, 31, 24);
                &[(44, 5, 8), (17, 10, 27), (4, 31, 12)]
            }
            Self::Fish => {
                sprite.drift(4, 30, 12);
                sprite.drift(33, 30, 27);
                &[(17, 17, 14), (35, 19, 19)]
            }
        };
        for &(x, y, width) in ledges {
            sprite.courses(x, y, width, &[SNOW, ICE]);
        }
    }

    fn sign_light(self, sprite: &mut Sprite) {
        let (left, top) = match self {
            Self::Station => (32, 19),
            Self::Studio => (16, 20),
            _ => (16, 16),
        };
        for y in top..top + 16 {
            for x in left..left + 16 {
                let key = self.rows()[y].as_bytes()[x];
                let light = match key {
                    b'W' => 0xffecaa,
                    b'I' => 0xffc367,
                    _ => continue,
                };
                sprite.depth = EAVE;
                sprite.dot(x as i32, y as i32, light | LIT);
            }
        }
    }
}

const LAMP: &[&str] = &[
    "..KK..", ".KJoK.", "KKIKKK", "KbdbNK", "KbdbNK", "KaabNK", ".KKKK.", "..JK..", "..KK..",
];

const RING: &[&str] = &[
    "...KKKKK...",
    "..KxWWWxK..",
    ".KwxIIIxxK.",
    "KwxKKKKKxxK",
    "KWI.....IWK",
    "KWI.....IWK",
    "KWI.....IWK",
    "KxxKKKKKxxK",
    ".KxxIIIxxK.",
    "..KxWWWxK..",
    "...KKKKK...",
];

fn stamp(sprite: &mut Sprite, left: i32, top: i32, rows: &[&str]) {
    for (dy, row) in rows.iter().enumerate() {
        let y = top + dy as i32;
        for (dx, key) in row.bytes().enumerate() {
            if key == b'.' {
                continue;
            }
            // At night the lower display panes are lit from within. Leave
            // the same blue glass on dormers and the skylight reflective.
            let ink = match (sprite.night && y >= 38, key) {
                (true, b'M' | b'e') => 0xffefac | LIT,
                (true, b'L' | b'f') => 0xffbe63 | LIT,
                (true, b'X') => 0xe58645 | LIT,
                _ => color(key),
            };
            sprite.dot(left + dx as i32, y, ink);
        }
    }
}

fn color(key: u8) -> Ink {
    match key {
        b'K' => LINE,
        b'J' => 0x39324b,
        b'H' => 0x694056,
        b'D' => 0x974e42,
        b'C' => 0xbf683e,
        b'B' => 0xe3944b,
        b'A' => 0xffc971,
        b'I' => 0xffe5a7,
        b'W' => 0xfff6d3,
        b'V' => 0x927987,
        b'G' => 0xbfaa9c,
        b'F' => 0xe6cbae,
        b'N' => 0x192d47,
        b'O' => 0x244459,
        b'P' => 0x1d656f,
        b'Q' => 0x178988,
        b'R' => 0x49b9a1,
        b'S' => 0x98e1bb,
        b'T' => 0xccf6dc,
        b'Z' => 0x233967,
        b'Y' => 0x365783,
        b'X' => 0x387db2,
        b'L' => 0x5bb9db,
        b'M' => 0x9fe5f2,
        b'z' => 0x591f3b,
        b'y' => 0xa3334a,
        b'x' => 0xdb444a,
        b'w' => 0xfa7054,
        b'v' => 0xff9c69,
        b's' => 0x905484,
        b'r' => 0xce70a0,
        b'p' => 0x354362,
        b'o' => 0x5a7192,
        b'm' => 0xa9c5cb,
        b'k' => 0x18453f,
        b'j' => 0x257253,
        b'i' => 0x489750,
        b'h' => 0x95c957,
        b'g' => 0xe5f58f,
        b'a' => 0xfe9d3e | LIT,
        b'b' => 0xffcd65 | LIT,
        b'c' => 0xffeb8f | LIT,
        b'd' => 0xfffcc2 | LIT,
        b'e' => 0x7cdbe1,
        b'f' => 0x429cbb,
        _ => unreachable!("unknown Marais pigment {key}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{Front, Kind, Plot, color, facade_seed, front};

    #[test]
    fn rear_clearance_and_sides_stay_inside_the_collision_plot() {
        for site in [
            Front::Station,
            Front::Clinic,
            Front::Market,
            Front::Studio,
            Front::Fish,
        ] {
            let width = if site == Front::Station { 96 } else { 64 };
            for (y, row) in site.rows().iter().enumerate() {
                assert_eq!(row.len(), width);
                assert!(row.starts_with('.') && row.ends_with('.'));
                for key in row.bytes().filter(|&b| b != b'.') {
                    assert!(y >= 4);
                    color(key);
                }
            }
        }
    }

    #[test]
    fn the_front_requires_its_original_address_and_single_door() {
        let plot = Plot {
            kind: Kind::Market,
            x: 40,
            y: 12,
            width: 8,
            height: 8,
            full_height: 64,
            door: 24,
            crop: 0,
            rear_inset: 0,
            double: false,
            seed: facade_seed("MN_GRAND_MARAIS_MART"),
            snow: false,
        };
        assert_eq!(front(plot), Some(Front::Market));
        assert_eq!(
            front(Plot {
                double: true,
                ..plot
            }),
            None
        );
        assert_eq!(front(Plot { x: 39, ..plot }), None);
        assert_eq!(front(Plot { seed: 0, ..plot }), None);
    }
}
