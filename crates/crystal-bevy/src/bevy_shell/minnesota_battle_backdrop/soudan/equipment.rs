//! The open bay between the opponent's HP bar and the player's back
//! portrait. The larger shapes read at the original LCD resolution.
use crystal_render_api::SoudanStation;

use super::{HOT, IRON, LAMP, ORE, RUST, STEEL, Scene, VOID, lamp};

const COPPER: u32 = 0x3b807b;
const MINT: u32 = 0x85ccae;

fn car(s: &mut Scene, x: i32) {
    for dx in [4, 14] {
        s.oval(x + dx, 44, 3, 3, VOID);
        s.oval(x + dx, 44, 1, 1, STEEL);
    }
    for (dx, r) in [(4, 3), (10, 5), (15, 2)] {
        s.oval(x + dx, 33, r, r, VOID);
        s.span(x + dx - 1, 34 - r, r, ORE);
    }
    s.post(x, 32, 19, 10, ORE);
    s.span(x, 32, 19, LAMP);
    s.span(x, 41, 19, VOID);
    for dx in [1, 8, 16] {
        s.post(x + dx, 33, 2, 8, IRON);
        s.span(x + dx, 34, 1, STEEL);
    }
}

fn pump(s: &mut Scene, sump: bool) {
    for x in [22, 44] {
        s.post(x, 12, 6, 36, VOID);
        s.post(x + 1, 13, 4, 35, COPPER);
        s.post(x + 1, 13, 1, 35, MINT);
        for y in [24, 41] {
            s.post(x - 1, y, 8, 3, IRON);
            s.span(x - 1, y, 8, STEEL);
        }
    }
    s.post(24, 34, 23, 5, IRON);
    s.span(24, 34, 23, STEEL);
    s.oval(35, 36, 7, 7, VOID);
    s.oval(35, 36, 6, 6, RUST);
    s.oval(35, 36, 4, 4, IRON);
    s.post(34, 31, 2, 11, RUST);
    s.post(30, 35, 11, 2, RUST);
    s.oval(35, 36, 1, 1, LAMP);
    if sump {
        s.post(0, 45, 52, 10, 0x224359);
        s.span(0, 45, 52, COPPER);
        for i in 0..13 {
            let x = (19 * i + s.1 / 2) % 48;
            s.span(x, 46 + i * 3 % 8, 1 + i % 4, if i % 4 == 0 { MINT } else { COPPER });
        }
    } else {
        s.oval(24, 31, 4, 4, IRON);
        s.oval(24, 31, 3, 3, LAMP);
        s.span(24, 30, 2, VOID);
        s.span(24, 31, 1, VOID);
        s.post(20, 47, 32, 2, STEEL);
    }
}

fn fan(s: &mut Scene) {
    s.oval(35, 33, 14, 14, VOID);
    s.oval(35, 33, 13, 13, STEEL);
    s.oval(35, 33, 12, 12, IRON);
    // Four curved blades behind a stationary wire guard.
    for blade in 0..4 {
        for r in 3..=11 {
            let a = std::f32::consts::FRAC_PI_2 * blade as f32
                + (s.1 % 48) as f32 * (std::f32::consts::TAU / 48.0)
                + 0.06 * r as f32;
            let (y, x) = a.sin_cos();
            let x = 35 + (r as f32 * x).round() as i32;
            let y = 33 + (r as f32 * y).round() as i32;
            s.oval(x, y, 2, 2, COPPER);
            s.span(x - 1, y - 1, 2, MINT);
        }
    }
    for x in -2i32..=2 {
        let h = 12 - x.abs() * 2;
        s.post(35 + 4 * x, 33 - h, 1, 2 * h, VOID);
    }
    s.oval(35, 33, 3, 3, VOID);
    s.oval(35, 33, 2, 2, RUST);
    s.span(34, 32, 2, HOT);
}

pub(super) fn paint(s: &mut Scene, station: SoudanStation) {
    use SoudanStation::{
        Crosscut, Greenstone, Haulage, LampRoom, MontanaStope, NightShift, OrePass, PumpRoom,
        Sump, SurveyLine, VentShaft,
    };
    match station {
        PumpRoom | Sump => pump(s, station == Sump),
        VentShaft => fan(s),
        Greenstone => {
            for (x, h) in [(22, 14), (31, 23), (42, 16), (49, 8)] {
                for i in 0..h {
                    let edge = x + (h - i) / 4;
                    let w = 3 + (i / 2).min(7);
                    s.span(edge, 48 - h + i, w, VOID);
                    s.span(edge + 1, 48 - h + i, w / 2, COPPER);
                    s.span(edge + 1, 48 - h + i, 1, if i < 4 { MINT } else { STEEL });
                }
            }
        }
        OrePass => {
            s.post(21, 17, 27, 9, VOID);
            for i in 0..10 {
                s.span(21 + i, 25 + i, 27 - 2 * i, ORE);
                s.span(22 + i, 25 + i, 3, RUST);
            }
            s.post(29, 35, 11, 4, IRON);
            s.span(29, 35, 11, STEEL);
            for (x, r) in [(25, 4), (31, 6), (39, 5), (45, 3)] {
                s.oval(x, 47, r, r, VOID);
                s.span(x - 2, 48 - r, 3, ORE);
            }
        }
        LampRoom | NightShift => {
            s.post(19, 26, 31, 21, VOID);
            for y in [29, 38] {
                s.span(20, y + 7, 29, STEEL);
                for x in [21, 28, 35, 42] {
                    let lit = station == LampRoom || x == 28;
                    s.post(x, y, 6, 7, IRON);
                    s.span(x + 1, y, 4, RUST);
                    s.post(x + 1, y + 2, 4, 3, if lit { LAMP } else { COPPER });
                    s.span(x + 2, y + 2, 1, if lit { HOT } else { MINT });
                }
            }
            if station == NightShift {
                lamp(s, 33, 22);
            }
        }
        Crosscut => {
            for i in 0..3 {
                let x = 18 + 4 * i;
                let y = 19 + 5 * i;
                let w = 32 - 8 * i;
                s.post(x, y, w, 47 - y, if i == 0 { ORE } else { IRON });
                s.span(x, y, w, if i == 0 { RUST } else { STEEL });
                s.post(x + 2, y + 3, w - 4, 44 - y, VOID);
            }
            s.post(32, 37, 3, 3, LAMP);
            for i in 0..7 {
                s.span(30 - i, 43 + i, 2, STEEL);
                s.span(36 + i, 43 + i, 2, STEEL);
            }
        }
        SurveyLine => {
            s.post(46, 20, 3, 28, VOID);
            for i in 0..7 {
                s.post(46, 20 + 4 * i, 2, 2, HOT);
                s.post(46, 22 + 4 * i, 2, 2, RUST);
            }
            for i in 0..14 {
                for d in [-1, 0, 1] {
                    s.span(30 + i * d / 2, 34 + i, 2, LAMP);
                }
            }
            s.post(27, 29, 8, 6, VOID);
            s.post(24, 28, 15, 4, STEEL);
            s.post(37, 27, 3, 6, IRON);
            s.span(37, 28, 2, MINT);
        }
        Haulage => {
            s.span(10, 47, 42, STEEL);
            car(s, 26);
        }
        MontanaStope => {
            s.span(0, 47, 68, STEEL);
            car(s, 29);
            car(s, 50);
            lamp(s, 47, 25);
        }
    }
}
