//! A three-cylinder cabinet driven entirely by the live slot machine.

mod icons;
#[cfg(test)]
mod tests;

use std::fmt::Write as _;

use crystal_core::systems::special_routines;

use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, NIGHT, Screen};
use crate::bevy_shell::{
    self, VisibleSlotActor, VisibleSlotMachine, VisibleSlotMachineAnimation as Animation,
    VisibleSlotMachinePhase as Phase,
};

const REELS: [usize; 3] = [39, 80, 121];
const TOP: usize = 37;
const PITCH: usize = 24;
const BOTTOM: usize = TOP + 3 * PITCH;
const WINE: Ink = [86, 22, 55];
const RUBY: Ink = [179, 35, 66];
const COPPER: Ink = [197, 97, 53];
const HONEY: Ink = [255, 213, 97];
const GLOW: Ink = [255, 252, 181];

// Core resolves ties by paying the last match in its line order.
pub(in crate::bevy_shell) fn winning_line(game: &VisibleSlotMachine) -> Option<[usize; 3]> {
    special_routines::slot_lines(game.bet)
        .iter()
        .rev()
        .find_map(|&(_, [a, b, c])| {
            let [left, middle, right] = &game.windows;
            (left[a] == middle[b] && middle[b] == right[c]).then_some([a, b, c])
        })
}

fn awarded(game: &VisibleSlotMachine) -> Option<[usize; 3]> {
    if game.phase == Phase::Result || matches!(game.animation, Animation::FlashResult { .. }) {
        winning_line(game)
    } else {
        None
    }
}

fn prompts(game: &VisibleSlotMachine) -> (String, &'static str) {
    let count = match special_routines::slot_lines(game.bet).len() {
        1 => "1 LINE".to_owned(),
        count => format!("{count} LINES"),
    };
    match game.phase {
        Phase::Betting if game.coins < u16::from(game.bet) => {
            ("NEED COINS   DOWN BET".into(), "B QUIT   SELECT GAMES")
        }
        Phase::Betting => (
            format!("UP/DOWN BET    {count}"),
            "A SPIN B QUIT SELECT GAMES",
        ),
        Phase::Spinning => {
            let cue = match game.animation {
                Animation::Spinning {
                    start_delay: 0,
                    requested_stop: false,
                } => "A STOP REEL",
                Animation::Spinning {
                    requested_stop: false,
                    ..
                } => "GET READY",
                Animation::FlashResult { .. } => return ("THREE IN A ROW!".into(), "MATCH"),
                Animation::SlowAdvance { .. } => "SLOW ROLL",
                Animation::Golem { .. } => "REEL NUDGE",
                Animation::Chansey { .. } => "COIN DROP",
                _ => "STOPPING",
            };
            (format!("REEL {} OF 3    {count}", game.next_reel), cue)
        }
        Phase::Result => {
            let status = match awarded(game) {
                Some(line) => {
                    let symbol = icons::symbol(&game.windows[0][line[0]]);
                    format!("3 × {}   {}", icons::name(symbol), game.message)
                }
                None => "NO MATCH".to_owned(),
            };
            let action = match game.animation {
                Animation::AwaitResult if game.coins == special_routines::GAME_CORNER_MAX_COINS => {
                    "CASE FULL    A CONTINUE"
                }
                Animation::AwaitResult => "A CONTINUE",
                _ => "PAYING OUT",
            };
            (status, action)
        }
        Phase::PlayAgain => {
            let choices = if game.yes_no_index == 0 {
                ">YES  NO"
            } else {
                " YES >NO"
            };
            (
                format!("PLAY AGAIN?  {choices}"),
                "A PICK B QUIT SELECT GAMES",
            )
        }
        Phase::RanOut if game.animation == Animation::None => ("OUT OF COINS".into(), "A LEAVE"),
        Phase::RanOut => ("OUT OF COINS".into(), "LEAVING"),
        Phase::Quitting => (String::new(), "THANKS FOR PLAYING"),
    }
}

pub(super) fn lines(game: &VisibleSlotMachine) -> String {
    let mut text = format!("SLOTS  COINS {}  BET {}\n", game.coins, game.bet);
    let winner = awarded(game);
    for row in 0..3 {
        for (reel, window) in game.windows.iter().enumerate() {
            let name = icons::name(icons::symbol(&window[row]));
            let mark = if winner.is_some_and(|line| line[reel] == row) {
                '*'
            } else {
                ' '
            };
            write!(text, "{mark}{name:<7}").expect("writing to String");
        }
        text.push('\n');
    }
    if game.phase == Phase::Betting {
        for group in icons::SYMBOLS.chunks(3) {
            for &symbol in group {
                let value = special_routines::slot_symbol_payout(symbol);
                write!(text, "{} {value}  ", icons::name(symbol)).expect("writing to String");
            }
            text.push('\n');
        }
    }
    let (status, action) = prompts(game);
    write!(text, "{status}\n{action}").expect("writing to String");
    text
}

pub(super) fn render(game: &VisibleSlotMachine) -> Vec<u8> {
    let mut lcd = Screen::new(true);
    lcd.rect(0, 0, 160, 144, NIGHT);
    let winner = awarded(game);
    marquee(&mut lcd, game, winner);
    cabinet(&mut lcd, game, winner);
    cylinders(&mut lcd, game, winner);
    nudge(&mut lcd, game);
    let (status, action) = prompts(game);
    super::center(
        &mut lcd,
        118,
        &status,
        if winner.is_some() { MINT } else { GOLD },
    );
    super::center(&mut lcd, 133, action, MINT);
    lcd.pixels()
}

fn marquee(lcd: &mut Screen, game: &VisibleSlotMachine, winner: Option<[usize; 3]>) {
    sparkle(lcd, 7, 7);
    super::label(lcd, 14, 4, "SLOTS", CREAM);
    super::label(lcd, 56, 4, &format!("BET {}", game.bet), MINT);
    super::label(lcd, 94, 4, &format!("COINS {:04}", game.coins), GOLD);
    lcd.rect(0, 14, 160, 1, GOLD);
    lcd.rect(0, 15, 160, 15, WINE);

    let hit = winner.map(|line| icons::symbol(&game.windows[0][line[0]]));
    let mut x = 4;
    for symbol in icons::SYMBOLS {
        let payout = special_routines::slot_symbol_payout(symbol).to_string();
        let width = 12 + 6 * payout.len();
        let lit = hit == Some(symbol);
        if lit {
            lcd.rect(x - 2, 16, width + 3, 13, HONEY);
        }
        icons::stamp(lcd, symbol, x, 17, 1);
        super::label(lcd, x + 12, 19, &payout, if lit { NIGHT } else { CREAM });
        x += width + 3;
    }
}

fn sparkle(lcd: &mut Screen, x: usize, y: usize) {
    lcd.rect(x - 3, y, 7, 1, GOLD);
    lcd.rect(x, y - 3, 1, 7, GOLD);
    lcd.rect(x - 1, y - 1, 3, 3, GLOW);
}

fn cabinet(lcd: &mut Screen, game: &VisibleSlotMachine, winner: Option<[usize; 3]>) {
    lcd.rect(0, 30, 160, 85, RUBY);
    lcd.rect(0, 30, 160, 1, HONEY);
    lcd.rect(0, 114, 160, 1, GOLD);
    for x in [0, 155] {
        lcd.rect(x, 31, 5, 83, WINE);
        lcd.rect(x + 1, 31, 3, 83, COPPER);
        lcd.rect(x + 1, 31, 1, 83, GOLD);
    }

    // Marquee bulbs chase the live strips and coin counter, with no idle clock.
    let tick = match game.animation {
        Animation::Payout { delay_counter, .. } => usize::from(delay_counter / 4),
        Animation::FlashResult { frames_remaining } => usize::from(frames_remaining / 2),
        _ => game.offsets[2],
    };
    for y in [33, 111] {
        for i in 0..19 {
            let x = i * 8 + 7;
            let lit = (i + tick).is_multiple_of(3);
            lcd.rect(x, y, 4, 3, WINE);
            lcd.rect(x, y - 1, 4, 3, if lit { HONEY } else { COPPER });
            lcd.rect(x + 1, y - 1, 2, 2, if lit { GLOW } else { GOLD });
        }
    }
    for (reel, &x) in REELS.iter().enumerate() {
        let selected = game.phase == Phase::Spinning && usize::from(game.next_reel) == reel + 1;
        lcd.rect(x - 20, TOP - 2, 40, BOTTOM - TOP + 4, WINE);
        lcd.rect(
            x - 19,
            TOP - 1,
            38,
            BOTTOM - TOP + 2,
            if selected { MINT } else { GOLD },
        );
        if selected {
            for y in 0..4 {
                lcd.rect(x - 6 + y * 2, 32 + y, 13 - y * 4, 1, MINT);
            }
        }
        for y in TOP..BOTTOM {
            let shade = match (y - TOP).min(BOTTOM - 1 - y) {
                0..=1 => [148, 115, 140],
                2..=4 => [199, 163, 159],
                5..=10 => [234, 202, 174],
                11..=20 => [255, 230, 192],
                21..=24 => CREAM,
                _ => [255, 253, 225],
            };
            lcd.rect(x - 18, y, 36, 1, shade);
        }
        for side in [x - 18, x + 16] {
            lcd.rect(side, TOP, 2, BOTTOM - TOP, [152, 108, 124]);
            lcd.rect(side, TOP + 4, 1, BOTTOM - TOP - 8, [224, 172, 142]);
        }
    }

    for &(_, rows) in special_routines::slot_lines(3) {
        let lit = winner.map_or_else(
            || {
                special_routines::slot_lines(game.bet)
                    .iter()
                    .any(|&(_, line)| line == rows)
            },
            |line| rows == line,
        );
        for side in [0, 2] {
            pointer(lcd, side == 2, rows[side], rows[0] != rows[2], lit);
        }
    }
    if let Some([first, _, last]) = winner {
        // Paint under the enamel so the paid symbols stay legible.
        let (left, right) = (16, 144);
        let height = |row| match (first != last, row) {
            (true, 0) => TOP + 6,
            (true, _) => BOTTOM - 6,
            _ => TOP + PITCH * row + PITCH / 2,
        };
        for x in left..=right {
            let y = (height(first) * (right - x) + height(last) * (x - left)) / (right - left);
            lcd.rect(x, y - 2, 1, 5, WINE);
            lcd.rect(x, y - 1, 1, 3, HONEY);
            lcd.rect(x, y, 1, 1, GLOW);
        }
    }
}

fn pointer(lcd: &mut Screen, right: bool, row: usize, diagonal: bool, lit: bool) {
    let color = if lit { GLOW } else { WINE };
    let x = |dx| if right { 159 - dx } else { dx };
    if diagonal {
        let y = |dy| if row == 0 { TOP - 1 + dy } else { BOTTOM - dy };
        for i in 0..7 {
            lcd.rect(x(9 + i), y(i), 1, 2, color);
            lcd.rect(x(9 + i), y(6), 1, 2, color);
            lcd.rect(x(15), y(i), 1, 2, color);
        }
    } else {
        let y = TOP + row * PITCH + PITCH / 2;
        for i in 0..5 {
            lcd.rect(x(11 + i), y - 4 + i, 1, 9 - 2 * i, color);
        }
    }
}

// The core rotates a whole symbol at a time. Interpolate the strip between
// those steps and clip the incoming fourth symbol to the cylinder opening.
fn scroll(game: &VisibleSlotMachine, reel: usize) -> usize {
    if let Animation::SlowAdvance {
        steps_remaining,
        frames_until_step,
        ..
    } = game.animation
        && reel == 2
        && steps_remaining != 0
    {
        return PITCH * usize::from(15 - frames_until_step) / 16;
    }
    let interval = match game.animation {
        Animation::Stopping {
            reel: which, mode, ..
        } if usize::from(which) == reel + 1 => {
            usize::from(bevy_shell::visible_slot_stop_interval(mode))
        }
        _ => 4,
    };
    PITCH * usize::from(game.spin_ticks[reel]) / interval
}

fn cylinders(lcd: &mut Screen, game: &VisibleSlotMachine, winner: Option<[usize; 3]>) {
    let incoming = special_routines::slot_windows(game.offsets.map(|offset| offset + 1));
    for (reel, &x) in REELS.iter().enumerate() {
        let shift = scroll(game, reel);
        let mut top = TOP + 1 - shift;
        if reel == 2 {
            top = top.saturating_add_signed(isize::from(game.background_y_offset));
        }
        for (row, name) in game.windows[reel].iter().enumerate() {
            let y = top + PITCH * row;
            if winner.is_some_and(|line| line[reel] == row) {
                lcd.rect(x - 14, y - 1, 28, 24, WINE);
                lcd.rect(x - 13, y, 26, 22, HONEY);
                sparkle(lcd, x + 12, y + 4);
            }
            icons::stamp(lcd, icons::symbol(name), x - 11, y, 2);
        }
        if shift > 0 {
            icons::stamp(lcd, incoming[reel][2], x - 11, top + 3 * PITCH, 2);
        }
    }
}

// The special stops send a rolling coin across the cabinet or toss one into
// the last reel. Follow the existing actor tracks, including their rebounds.
fn nudge(lcd: &mut Screen, game: &VisibleSlotMachine) {
    if let Some(VisibleSlotActor::Golem { x, y_offset, .. }) = game.actor {
        coin(lcd, x, 99 + y_offset, 9);
    }
    if let Some(VisibleSlotActor::Chansey { x, frame, .. }) = game.actor {
        let x = x as usize;
        let y = 75 + usize::from(frame % 2);
        lcd.rect(x - 8, y - 4, 16, 9, WINE);
        lcd.rect(x - 6, y - 3, 12, 6, COPPER);
        lcd.rect(x - 4, y - 1, 8, 2, HONEY);
        if let Some(VisibleSlotActor::Egg { x, y_offset }) = game.secondary_actor {
            coin(lcd, x, 73 + y_offset, 6);
        }
    }
}

fn coin(lcd: &mut Screen, x: i16, y: i16, radius: i16) {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let point = ((x + dx) as usize, (y + dy) as usize);
            let distance = dx * dx + dy * dy;
            if point.0 >= 160 || !(TOP..BOTTOM).contains(&point.1) || distance > radius * radius {
                continue;
            }
            let ink = if distance > (radius - 1).pow(2) {
                WINE
            } else if distance > (radius - 3).pow(2) {
                if dx + dy < 0 { GLOW } else { COPPER }
            } else if (dx + x / 2).rem_euclid(8) <= 1 {
                GLOW
            } else {
                HONEY
            };
            lcd.rect(point.0, point.1, 1, 1, ink);
        }
    }
}

#[cfg(test)]
pub(super) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    tests::frames()
}
