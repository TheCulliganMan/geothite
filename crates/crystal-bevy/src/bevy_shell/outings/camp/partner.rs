//! Close-up activities share a portrait, including the partner's shiny palette.
use crystal_core::models::pokemon::Pokemon;
use crystal_core::northstar::day;
use crystal_core::state::GameState;

use super::super::super::visible_pokemon_is_shiny;
use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SKY, wave};
use super::super::{Visit, scenery};
use super::{ACTIVITIES, habits, kitchen, memory};

pub(super) struct Reaction {
    pub(super) since: u32,
    pub(super) gain: u8,
}

pub(super) fn heart(c: &mut Canvas, x: i32, y: i32, filled: bool) {
    let color = if filled { RED } else { SKY };
    c.oval(x - 2, y - 2, 2, 2, color);
    c.oval(x + 2, y - 2, 2, 2, color);
    for i in 0..4 {
        c.rect(x - 3 + i, y + i, 7 - 2 * i, 1, color);
    }
    if !filled {
        c.rect(x - 2, y - 2, 5, 3, NAVY);
    }
    c.dot(x - 2, y - 3, PAPER);
}

fn portrait(c: &mut Canvas, mon: &Pokemon, v: &Visit, x: i32, lean: i32) {
    let t = v.time();
    scenery::shore(c, v.sky, t);
    scenery::air(c, v.sky, t);
    c.header(
        &mon.nickname.chars().take(12).collect::<String>(),
        habits::trait_name(mon),
    );
    c.oval(x, 89, 30, 4, NIGHT);
    let feet = 90 - wave(t, 25, 2);
    if let Some(frame) = v
        .art
        .portrait(&mon.species.id, visible_pokemon_is_shiny(mon), t / 22)
    {
        c.portrait(frame, x + lean, feet, frame.width().min(64) as i32);
    } else {
        c.walker(v.art.partner(mon), x + lean, feet, 4, 0, t / 24);
    }
    c.rect(0, 95, 160, 35, NAVY);
}

pub(super) fn pet(c: &mut Canvas, mon: &Pokemon, v: &Visit, hand: i32, strokes: u8) {
    portrait(c, mon, v, 80, hand * 3);
    let x = 80 + hand * 17;
    c.oval(x, 41, 6, 4, NIGHT);
    c.oval(x, 40, 5, 3, PAPER);
    for i in 0..3 {
        c.rect(x - 3 + i * 3, 34 + (i - 1i32).abs(), 2, 6, PAPER);
    }
    if strokes > 0 {
        heart(c, x + 10 * hand, 31 - wave(v.time(), 23, 6), true);
    }
    for i in 0..5 {
        heart(c, 40 + i * 20, 104, i < i32::from(strokes));
    }
    let hint = match hand {
        0 => "TRY EITHER SIDE",
        -1 => "NEXT RIGHT OR A",
        _ => "NEXT LEFT OR A",
    };
    c.center(116, &format!("{strokes}/5  {hint}"), MINT);
    c.footer("L/R OR A   PET    B BACK");
}

pub(super) fn draw(
    c: &mut Canvas,
    state: &GameState,
    mon: &Pokemon,
    v: &Visit,
    choice: usize,
    reaction: Option<&Reaction>,
) {
    portrait(c, mon, v, 42, 0);
    let m = memory(state, mon);
    let today = day(&state.time);
    let done = [m.last_pet, m.last_game, m.last_meal];
    c.frame(83, 17, 74, 75, NIGHT, NAVY);
    for (i, label) in ACTIVITIES.iter().enumerate() {
        let y = 22 + i as i32 * 14;
        let selected = i == choice;
        if selected {
            c.rect(86, y - 3, 68, 13, GOLD);
        }
        let mark = if selected { ">" } else { " " };
        let checked = if done.get(i) == Some(&today) {
            " DONE"
        } else {
            ""
        };
        c.text(
            90,
            y,
            &format!("{mark}{label}{checked}"),
            if selected { NIGHT } else { PAPER },
        );
    }
    let t = v.time();
    if let Some(result) =
        reaction.filter(|r| v.text || v.reduced || v.clock.wrapping_sub(r.since) < 160)
    {
        for i in -1..=1 {
            heart(c, 42 + 17 * i, 26 - wave(t + i * 8, 20, 6), true);
        }
        let reply = [
            "PUSHES INTO YOUR PALM",
            "NODS OFF IN YOUR HAND",
            "CHECKS YOUR OTHER HAND",
            "NUZZLES INTO YOUR HAND",
            "DARTS BACK FOR MORE",
            "LIFTS ITS CHIN HIGH",
        ][habits::temperament(mon)];
        c.center(98, reply, GOLD);
        let gain = match result.gain {
            0 if mon.happiness == u8::MAX => "BOND FULL".to_owned(),
            0 => "FIRST PET COUNTS EACH DAY".to_owned(),
            n => format!("BOND +{n}"),
        };
        c.center(120, &gain, PAPER);
    } else {
        c.center(98, habits::mood(mon, &m, v.sky, t), GOLD);
        let fav = habits::favorite(mon, &m);
        c.center(120, &format!("LOVES {}", kitchen::RECIPES[fav]), PAPER);
    }
    c.text(5, 109, &format!("BOND {}", mon.happiness), MINT);
    c.meter(57, 110, 38, i32::from(mon.happiness), 255, RED);
    c.text(101, 109, &format!("PLAY {}", m.games.min(999)), SKY);
    c.footer("L/R TEAM U/D A PICK B BACK");
}
