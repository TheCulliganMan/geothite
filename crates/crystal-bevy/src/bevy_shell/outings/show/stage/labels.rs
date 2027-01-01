//! The same Bevy text and colored backplates used by the field status banner.
//! No creature sprites, bitmap screens, art banks or classic camera surfaces.
use bevy::prelude::{Color, Commands, Sprite, Text2d, TextColor, TextFont, Transform, Vec2};
use crystal_core::state::GameState;

use super::super::appeal::{CARE, CLASSES, HINTS, PRIZES, RANKS};
use super::super::display::HELP;
use super::super::{Phase, STYLES, Show};
use super::FieldCommandMarker;

const CREAM: Color = Color::srgb(1., 0.97, 0.86);
const MINT: Color = Color::srgb(0.51, 0.94, 0.81);
const GOLD: Color = Color::srgb(1., 0.80, 0.36);
const PURPLE: Color = Color::srgb(0.86, 0.72, 1.);
const NAVY: Color = Color::srgba(0.035, 0.081, 0.145, 0.93);
const BLUE: Color = Color::srgb(0.14, 0.29, 0.39);

fn plate(commands: &mut Commands, y: f32, width: f32, height: f32, color: Color) {
    commands.spawn((
        Sprite::from_color(color, Vec2::new(width, height)),
        Transform::from_xyz(0., y, 3.65),
        FieldCommandMarker,
    ));
}

fn text(commands: &mut Commands, x: f32, y: f32, size: f32, width: f32, ink: Color, s: &str) {
    let fit = (width / (s.chars().count().max(1) as f32 * 0.61)).min(size);
    commands.spawn((
        Text2d::new(s),
        TextFont::from_font_size(fit),
        TextColor(ink),
        Transform::from_xyz(x, y, 3.9),
        FieldCommandMarker,
    ));
}

pub(super) fn draw(c: &mut Commands, g: &Show, state: &GameState) {
    use Phase::*;
    let me = &g.entrants[0];
    let record = g.record(state);
    let rank = RANKS[g.rank];
    let class = CLASSES[g.class];
    let mut caption = |label: &str, title: &str, detail: &str, controls: &str, ink: Color| {
        plate(c, -211., 596., 122., NAVY);
        plate(c, -148., 596., 3., ink);
        text(c, 0., -166., 16., 570., ink, &label.to_uppercase());
        text(c, 0., -196., 30., 571., CREAM, title);
        text(c, 0., -226., 18., 566., MINT, detail);
        text(c, 0., -253., 15., 565., CREAM, controls);
    };
    if g.quit {
        caption(
            "Show ring",
            "Leave the ring?",
            "This entry will not be scored.",
            "A  Leave      B  Stay",
            GOLD,
        );
        return;
    }
    match g.phase {
        Desk => caption(
            "Best in Show",
            [
                "Enter the ring",
                "How to compete",
                "Ribbon case",
                "Wall of fame",
                "Talk to judge",
            ][g.cursor],
            &format!("{}   /   {} wins", me.name, record.wins),
            "Left/right  Partner    Up/down  Menu    A  Choose",
            GOLD,
        ),
        Class => caption(
            &format!("Class {} of 5", g.cursor + 1),
            CLASSES[g.cursor],
            [
                "Charm and expression",
                "Grace and precision",
                "Speed and power",
                "Clever combinations",
                "Play to the stands",
            ][g.cursor],
            "Left/right  Class     A  Choose     B  Back",
            GOLD,
        ),
        Rank => caption(
            class,
            RANKS[g.cursor],
            if g.cursor <= g.tier(state) {
                PRIZES[g.cursor]
            } else {
                "Win the previous rank first"
            },
            "Left/right  Rank     A  Register     B  Back",
            GOLD,
        ),
        Care => {
            let wanted = g
                .wanted()
                .into_iter()
                .find(|v| !g.care.contains(v))
                .unwrap_or(0);
            let cue = if g.response.is_empty() || g.reduced || g.age() > 70 {
                HINTS[wanted]
            } else {
                g.response
            };
            caption(
                &format!("Inspection    {} / 3", g.care.len() + 1),
                CARE[g.cursor],
                cue,
                "Left/right  Care     A  Use     B  Quit",
                MINT,
            );
        }
        Inspection => caption(
            "Inspection",
            &format!("{} / 20", me.marks[0]),
            g.response,
            "A  Walk the ring",
            MINT,
        ),
        Walk => {
            let w = &g.course;
            caption(
                &format!(
                    "Figure eight   {} / 13     Handling  {} / 30",
                    w.index + 1,
                    w.score()
                ),
                w.instruction(),
                if w.message.is_empty() {
                    "Keep clear of both cones"
                } else {
                    w.message
                },
                "D-pad  Walk      A  Cue      B  Quit",
                GOLD,
            );
        }
        WalkScore => caption(
            "Handling",
            &format!("{} / 30", me.marks[1]),
            if me.marks[1] >= 20 {
                "Signature ready!"
            } else {
                "Land a combo to unlock your signature"
            },
            "A  Begin showcase",
            MINT,
        ),
        Choose => {
            let p = me.preview(g.cursor, g.turn(g.beat));
            let act = me.act(g.cursor);
            let title = if p.locked.is_some() {
                act.to_string()
            } else {
                format!("{}    +{}", act.replace('_', " "), p.points)
            };
            let hint = if let Some(lock) = p.locked {
                lock
            } else if p.tired {
                "Low focus -4"
            } else if p.repeat {
                "Repeat -4"
            } else if p.combo || act == "SIGNATURE" {
                &p.title
            } else if p.ovation {
                "Standing ovation +3"
            } else {
                match act {
                    "AGILITY" => "First next, then Pose",
                    "PROTECT" => "Guard, then Finale",
                    "BOW" => "Last +3, then signature",
                    _ => CLASSES[p.class],
                }
            };
            caption(
                &format!(
                    "{}     Turn {}/5     Order {}/4",
                    CLASSES[g.theme()],
                    g.round + 1,
                    g.beat + 1
                ),
                &title,
                &format!(
                    "{}   /   Focus {}>{}   Crowd {}>{}",
                    hint, me.focus, p.focus, g.crowd, p.crowd
                ),
                "Left/right  Move    A  Perform    B  Quit",
                GOLD,
            );
        }
        Act => {
            if let Some(p) = &g.outcome {
                let e = &g.entrants[g.current()];
                let call = if p.ovation {
                    "Standing ovation!"
                } else if p.combo {
                    "Combination!"
                } else if p.repeat {
                    "Seen it before"
                } else if p.tired {
                    "Out of breath"
                } else {
                    CLASSES[p.class]
                };
                caption(
                    &format!("{}      +{} points", e.species, p.points),
                    &p.title,
                    &format!("{}     Crowd {}/5    Total {}", call, g.crowd, e.score()),
                    "A  Next performance",
                    GOLD,
                );
            }
        }
        Award => {
            let order = g.podium();
            let e = &g.entrants[order[0]];
            let first = order[0] == 0;
            let verdict = match order {
                [0, ..] => "You win!",
                [_, 0, ..] => "Second place / Red ribbon",
                [_, _, 0, _] => "Third place / White ribbon",
                _ => "First place",
            };
            caption(
                &format!("{}    /    {}", rank, verdict),
                if first { &e.name } else { &e.species },
                &format!("{}    /    {} points", PRIZES[g.rank], e.score()),
                "A  Return to judge",
                if g.rank >= 2 { PURPLE } else { GOLD },
            );
        }
        Gallery => {
            if let Some(w) = &state.northstar.show.portraits[g.cursor] {
                caption(
                    &format!("Wall of fame   /   {}", CLASSES[g.cursor]),
                    &w.name,
                    &format!("{}    /    {} points", RANKS[usize::from(w.rank)], w.score),
                    "Left/right  Portraits     B  Back",
                    PURPLE,
                );
            } else {
                caption(
                    "Wall of fame",
                    CLASSES[g.cursor],
                    "Your champion goes here",
                    "Left/right  Portraits     B  Back",
                    PURPLE,
                );
            }
        }
        Guide | Lineup | Standings | Cabinet => board(c, g, state),
    }
}

fn board(c: &mut Commands, g: &Show, state: &GameState) {
    plate(c, -65., 594., 404., NAVY);
    plate(c, 139., 594., 3., GOLD);
    let (title, info, footer) = match g.phase {
        Phase::Guide => {
            let page = HELP[g.cursor];
            for (n, line) in page[1..].iter().enumerate() {
                text(c, 0., 29. - n as f32 * 53., 21., 542., CREAM, line);
            }
            (
                page[0],
                format!("Ring handbook    {} / {}", g.cursor + 1, HELP.len()),
                "Left/right  Turn page     B  Exit",
            )
        }
        Phase::Cabinet => {
            let record = g.record(state);
            for (i, rank) in record.ribbons.into_iter().enumerate() {
                let y = 28. - i as f32 * 43.;
                let color = if i == g.cursor { GOLD } else { CREAM };
                text(c, -144., y, 17., 208., color, CLASSES[i]);
                text(
                    c,
                    53.,
                    y,
                    17.,
                    191.,
                    if rank > 2 { PURPLE } else { MINT },
                    if rank > 0 {
                        RANKS[usize::from(rank) - 1]
                    } else {
                        "-"
                    },
                );
                text(c, 217., y, 17., 104., color, &format!("{} / 5", rank));
            }
            let pinned = [
                "None",
                "Open blue",
                "Junior blue",
                "Champion purple",
                "Grand purple",
                "Best in Show",
                "Red",
                "White",
            ];
            text(
                c,
                0.,
                -187.,
                16.,
                553.,
                GOLD,
                &format!(
                    "Pinned  {}   /   Best  {}",
                    pinned[usize::from(record.accessory)],
                    record.best[g.cursor]
                ),
            );
            (
                "Ribbon case",
                format!(
                    "{} wins    Red {}    White {}",
                    record.wins, record.placings[0], record.placings[1]
                ),
                "Up/down  Class    A  Pin ribbon    B  Back",
            )
        }
        _ => {
            let scores = g.phase == Phase::Standings;
            let order = if scores { g.podium() } else { g.order };
            for (n, i) in order.into_iter().enumerate() {
                let y = 11. - n as f32 * 57.;
                let e = &g.entrants[i];
                let tone = if i == 0 { GOLD } else { CREAM };
                if i == 0 {
                    c.spawn((
                        Sprite::from_color(BLUE, Vec2::new(562., 51.)),
                        Transform::from_xyz(0., y, 3.75),
                        FieldCommandMarker,
                    ));
                }
                text(c, -186., y + 10., 19., 164., tone, &e.species);
                text(
                    c,
                    -186.,
                    y - 11.,
                    14.,
                    164.,
                    MINT,
                    if i == 0 { "You" } else { &e.name },
                );
                if scores {
                    text(
                        c,
                        32.,
                        y,
                        19.,
                        220.,
                        CREAM,
                        &format!("{} + {} + {}", e.marks[0], e.marks[1], e.marks[2]),
                    );
                    text(c, 218., y, 25., 86., tone, &e.score().to_string());
                } else {
                    text(
                        c,
                        112.,
                        y,
                        19.,
                        271.,
                        tone,
                        if i == 0 {
                            CLASSES[g.class]
                        } else {
                            STYLES[e.style]
                        },
                    );
                }
            }
            if scores {
                (
                    RANKS[g.rank],
                    format!("Turn {}/5    Inspection + Handling + Showcase", g.round + 1),
                    if g.round == 4 {
                        "A  Present the award"
                    } else {
                        "A  Next turn"
                    },
                )
            } else {
                (
                    "Roll call",
                    RANKS[g.rank].to_owned(),
                    "A  Prepare    B  Back",
                )
            }
        }
    };
    text(c, 0., 102., 27., 549., GOLD, title);
    text(c, 0., 65., 17., 550., MINT, &info);
    text(c, 0., -237., 16., 548., CREAM, footer);
}
