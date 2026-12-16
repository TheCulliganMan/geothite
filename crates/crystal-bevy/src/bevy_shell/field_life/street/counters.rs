//! Small, clock-driven storefronts layered on the real service buildings.
//! All coordinates are relative to the authenticated facade, with zero at
//! the top of the pavement. Keep the complete walking aperture unobstructed.
mod goods;
mod lights;

use super::{Period, Street};

#[derive(Clone, Copy)]
pub(in crate::bevy_shell) enum Counter {
    Market,
    Supply,
    Garden,
    Kitchen,
    Stage,
    Library,
    Landing,
    Station,
    Clinic,
}

// Five-pixel local emblems. Riverboat, pulse, drum, mill, folded star,
// quarry prism, crossed skates, bobber, spruce, falls, lift bridge, sail,
// paddle, ember, spring, skipping stone, windmill, snowflake and wave.
const FLAGS: [(u32, [u8; 5]); 19] = [
    (0xd84c60, [4, 14, 4, 31, 14]),
    (0xcd3d74, [0, 8, 21, 2, 0]),
    (0xca522e, [14, 31, 21, 31, 14]),
    (0x54549f, [4, 14, 21, 14, 4]),
    (0x9a4585, [4, 31, 14, 10, 17]),
    (0xa75263, [14, 17, 21, 10, 4]),
    (0x2677af, [17, 10, 4, 10, 27]),
    (0xc95050, [4, 4, 14, 14, 4]),
    (0x248074, [4, 14, 4, 31, 4]),
    (0x256c96, [31, 13, 9, 21, 10]),
    (0xa24940, [17, 27, 21, 31, 17]),
    (0x3276ac, [4, 12, 14, 31, 14]),
    (0x268265, [1, 2, 12, 24, 16]),
    (0xda5037, [4, 10, 27, 17, 14]),
    (0x4475a6, [10, 17, 4, 14, 31]),
    (0x2b8799, [0, 6, 13, 17, 14]),
    (0xa96233, [9, 10, 4, 10, 18]),
    (0x636fc9, [21, 14, 31, 14, 21]),
    (0x3472bc, [0, 9, 22, 0, 27]),
];

const INK: u32 = 0x292341;
const CEDAR: u32 = 0x764147;
const OAK: u32 = 0xbc6949;
const MINT: u32 = 0x65eaba;
const GILT: u32 = 0xffb94b;
const GLOW: u32 = 0xfff6ce;
const ROSE: u32 = 0xeb546a;

struct Paint<'a> {
    dot: &'a mut dyn FnMut(i32, i32, u32, u8),
    street: Street,
    counter: Counter,
    t: i32,
    width: i32,
    traffic: i32,
    door: i32,
    bottom: i32,
}

impl Counter {
    /// Use only the same plot dimensions, door and projection as the retained
    /// building. The street itself owns the foreground and camera translation.
    pub(in crate::bevy_shell) fn draw(
        self,
        street: Street,
        [width, bottom, door]: [i32; 3],
        double: bool,
        tick: usize,
        put: &mut impl FnMut(i32, i32, u32, u8),
    ) {
        if width < 48 || bottom < 43 {
            return;
        }
        let mut p = Paint {
            dot: put,
            street,
            counter: self,
            t: (tick % 11520) as i32,
            width,
            traffic: if double { 17 } else { 10 },
            door,
            bottom,
        };
        let sales = matches!(
            self,
            Self::Market | Self::Supply | Self::Kitchen | Self::Garden
        );
        let after_dark = matches!(street.period, Period::Show | Period::Late);
        let show = street.period == Period::Show;
        if sales || matches!(self, Self::Stage | Self::Landing) && show {
            p.garland();
            p.banner();
        }
        if sales {
            p.goods();
        } else if matches!(self, Self::Station | Self::Landing) {
            p.departure();
        } else if matches!(self, Self::Library) && !after_dark {
            p.books();
        }
        if matches!(street.period, Period::Setup) || after_dark {
            p.lamps();
        } else if matches!(self, Self::Clinic) {
            p.pulse();
        }
        if show && matches!(self, Self::Stage | Self::Market | Self::Kitchen) {
            p.music();
        }
    }
}

impl Paint<'_> {
    fn ink(&mut self, x: i32, y: i32, color: u32, alpha: u8) {
        if x >= 0
            && x < self.width
            && y >= -self.bottom
            && y < 0
            && (y < -20 || (x - self.door).abs() >= self.traffic)
        {
            (self.dot)(x, y + self.bottom, color, alpha);
        }
    }

    fn dot(&mut self, x: i32, y: i32, color: u32) {
        self.ink(x, y, color, 255);
    }

    fn band(&mut self, left: i32, y: i32, width: i32, color: u32) {
        for x in left..left + width {
            self.dot(x, y, color);
        }
    }

    fn glyph(&mut self, left: i32, y: i32, rows: &[&str]) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, c) in row.bytes().enumerate() {
                let color = match c {
                    b'#' => INK,
                    b'e' => CEDAR,
                    b'o' => OAK,
                    b'a' => GILT,
                    b'+' => GLOW,
                    b'p' => ROSE,
                    b'b' => 0x5f96de,
                    b'v' => 0x326145,
                    b'g' => 0x70ac56,
                    b'w' => 0xffffff,
                    b't' => MINT,
                    b'r' => FLAGS[self.street.town].0,
                    _ => continue,
                };
                self.dot(left + dx as i32, y + dy as i32, color);
            }
        }
    }

    fn bay(&self) -> i32 {
        if self.door < self.width / 2 {
            self.width - 12
        } else {
            11
        }
    }
}
