//! Short pixel accents behind the silhouette. Ink is sampled from the
//! current form. Keep attack effects, idle poses and shiny stars clear.

use super::choreography::{Action, Cel};

type Pixel = [u8; 4];
type Stamp = &'static [&'static str];

// Three exposures per detail. # is shadow, + is the local colour and
// o is the tiny paper highlight. The last row sits on the baseline.
const PETAL: [Stamp; 3] = [
    &[".##", "#o+#", ".##"],
    &["..##", ".#o+#", "#o++#", "#++#", ".##"],
    &["...#", ".##+#", "#o+#", ".##"],
];
const DUST: [Stamp; 3] = [
    &["..##", ".#o+#", "#++++##"],
    &[".##", "#o+#..##", ".+++.#+#", "...++..++"],
    &[".+....#", "....++", ".......+"],
];
const SPRAY: [Stamp; 3] = [
    &[".##", "#o+#", ".+#", "..+"],
    &[".#", "#o#..#", "#o+#.o", ".++#", "..+"],
    &[".o...+", ".+.", "....o+"],
];
const GLINT: [Stamp; 3] = [
    &[".+", "+o+", ".+"],
    &["...+", "...o", "..+o+", "+ooooo+", "..+o+", "...o", "...+"],
    &["..o", ".....+", "o", "...o"],
];
const AIR: [Stamp; 3] = [
    &[".++", "+oo++"],
    &["...++++", ".+oooo", "+oo", "++"],
    &["...oo..", ".+", "+", "....o+"],
];
const CALL: [Stamp; 3] = [
    &[".+", "+o", "+o", ".+"],
    &["..+", ".+o", "+o", "+o", "+o", ".+o", "..+"],
    &[
        "...+", ".+o", ".o..+", "+o", "+o", "+o", ".o..+", ".+o", "...+",
    ],
];

pub(super) fn draw(action: Action, cel: Cel, pixels: &mut [Pixel], width: usize, back: bool) {
    let (stamps, delayed) = match action {
        Action::Pounce | Action::Spring | Action::Stomp => (DUST, true),
        Action::Swim | Action::Dive => (SPRAY, false),
        Action::Bloom => (PETAL, false),
        Action::Cast => (GLINT, false),
        Action::Flutter | Action::Charge => (AIR, false),
        Action::Call => (CALL, false),
    };
    let first = if delayed { Cel::Follow } else { Cel::Release };
    let Some(step) = (cel as usize)
        .checked_sub(first as usize)
        .filter(|&s| s < 3)
    else {
        return;
    };
    let mut left = width;
    let mut right = 0;
    let mut top = width;
    let mut bottom = 0;
    let mut ink = [0; 4];
    for (i, &pixel) in pixels.iter().enumerate() {
        if pixel[3] == 0 {
            continue;
        }
        left = left.min(i % width);
        right = right.max(i % width);
        top = top.min(i / width);
        bottom = bottom.max(i / width);
        if ink[3] == 0 && pixel != [255; 4] && pixel != [0, 0, 0, 255] {
            ink = pixel;
        }
    }
    if ink[3] == 0 {
        return;
    }
    let shadow = [ink[0] / 2, ink[1] / 2, ink[2] / 2, 255];
    let stamp = stamps[step];
    let extent = stamp.iter().map(|row| row.len()).max().unwrap_or(0);
    let height = bottom - top;
    for mirror in [false, true] {
        if (action == Action::Call && mirror != back)
            || (action == Action::Charge && mirror == back)
        {
            continue;
        }
        let edge = if mirror { width - 1 - right } else { left };
        let travel = step * 2;
        let x = (edge + if delayed { 3 } else { 1 })
            .saturating_sub(extent + travel)
            .min(width - extent);
        let base = match action {
            Action::Pounce | Action::Spring | Action::Stomp => bottom.saturating_sub(step),
            Action::Swim | Action::Dive => top + height * 4 / 5,
            Action::Call => top + height / 2 + stamp.len() / 2,
            _ if mirror => top + height / 2,
            _ => top + height / 3,
        };
        let rise = if delayed || action == Action::Call {
            0
        } else {
            travel
        };
        let y = (base + 1)
            .saturating_sub(stamp.len() + rise)
            .min(width - stamp.len());
        for (dy, row) in stamp.iter().enumerate() {
            for (dx, mark) in row.bytes().enumerate() {
                let col = if mirror { width - 1 - x - dx } else { x + dx };
                let pixel = &mut pixels[(y + dy) * width + col];
                if pixel[3] == 0 {
                    *pixel = match mark {
                        b'#' => shadow,
                        b'+' => ink,
                        b'o' => [255; 4],
                        _ => continue,
                    };
                }
            }
        }
    }
}
