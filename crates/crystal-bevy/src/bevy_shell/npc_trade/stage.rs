//! A pair of illuminated Link Cable tracks over the lake. Travel has two
//! separate lanes so both balls stay legible when they cross at the center.
use bevy::prelude::{Assets, Image};
use crystal_runtime::RuntimeShellSnapshot;

use super::art::{Portrait, center, fit, header, item};
use super::{ARRIVAL, OPEN, RECALL, RECEIPT, Reveal, TRANSIT, WELCOME};
use crate::bevy_shell::battle_panel::{CORAL, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use crate::bevy_shell::{BevyRuntimeShell, RenderedTilesetArt, capture_art, northstar_window};

const INDIGO: Ink = [30, 44, 86];
const BLUE: Ink = [48, 75, 121];
const SKY: Ink = [120, 201, 218];
const ICE: Ink = [208, 246, 233];
const SHADE: Ink = [10, 19, 44];

fn lake(p: &mut Panel, frame: usize) {
    let colors = [
        INDIGO,
        BLUE,
        [85, 117, 164],
        [148, 162, 194],
        [242, 191, 173],
        [255, 216, 154],
    ];
    for (row, &ink) in colors.iter().enumerate() {
        p.rect(0, 16 + row * 10, 160, 10, ink);
    }
    // The aurora rolls behind the approaching capsules, never over a sprite.
    for x in 0..160 {
        let wave = (x + frame / 3) % 92;
        let y = 20 + wave.min(92 - wave) / 3 + x / 24;
        let height = 5 + (x * 17 % 4) + (x / 8 % 3);
        p.rect(x, y, 1, height, [46, 117, 148]);
        p.rect(x, y + height - 2, 1, 2, [73, 166, 167]);
        if x % 4 != 0 {
            p.rect(x, y + height, 1, 1, MINT);
        }
        let edge = x.min(159 - x);
        let ridge = 53 + edge / 6 + (x / 3 % 6);
        p.rect(x, ridge, 1, 76 - ridge, BLUE);
        p.rect(x, ridge + 5, 1, 71 - ridge, INDIGO);
    }
    for k in 0..24 {
        let x = 5 + k * 59 % 150;
        let y = 19 + (k * 13 + k * k) % 29;
        if (frame / 8 + k) % 13 == 0 {
            northstar_window::star(p, x, y, ICE);
        } else {
            p.rect(x, y, 1, 1, ICE);
        }
    }
    for (x, height) in [
        (5, 25),
        (14, 18),
        (23, 22),
        (34, 16),
        (42, 10),
        (118, 10),
        (128, 16),
        (136, 24),
        (144, 19),
        (154, 29),
    ] {
        for dy in 0..height {
            let r = (dy / 4).min(5_usize).saturating_sub(dy % 4 / 2);
            p.rect(x - r, 75 + dy - height, 2 * r + 1, 1, SHADE);
        }
    }
    p.rect(0, 74, 160, 27, INDIGO);
    p.rect(0, 74, 160, 1, SKY);
    for row in 0..12 {
        let width = 34 - 2 * row;
        let x = 79 + (frame / 5 + row * 7) % 9 - width / 2;
        p.rect(x, 76 + 2 * row, width, 1, if row < 4 { GOLD } else { SKY });
        for k in 0..5 {
            let offset = (k * 31 + row * 17 + frame / 4) % 154;
            p.rect(offset, 76 + 2 * row, 4, 1, BLUE);
        }
    }
}

fn pad(p: &mut Panel, x: usize, y: usize, radius: usize, ink: Ink) {
    for (i, trim) in [7, 3, 1, 0, 0, 1, 3, 7].into_iter().enumerate() {
        let edge = radius - trim;
        p.rect(x - edge, y + i + 4, edge * 2, 1, SHADE);
        p.rect(x - edge, y + i + 2, edge * 2, 1, BLUE);
        p.rect(x - edge, y + i, edge * 2, 1, ink);
        if (2..6).contains(&i) {
            p.rect(x + 3 - edge, y + i, 2 * edge - 6, 1, LAKE);
        }
    }
    p.rect(x - 3, y + 8, 6, 2, PAPER);
}

fn cable(p: &mut Panel, t: usize, outgoing: &str) {
    for (x, accent) in [(16, CORAL), (144, MINT)] {
        pad(p, x, 83, 15, accent);
        p.rect(x - 10, 29, 20, 56, SHADE);
        p.rect(x - 8, 30, 16, 54, BLUE);
        p.rect(x - 7, 30, 14, 3, ICE);
        for i in 0..4 {
            p.rect(x - 6, 37 + 12 * i, 12, 6, NIGHT);
            p.rect(
                x - 4,
                38 + 12 * i,
                8,
                3,
                if (t / 5 + i) % 4 == 0 { PAPER } else { accent },
            );
        }
    }
    // Ease away from each socket and brake into the opposite socket.
    let distance = 128 * t * t * (216 - 2 * t) / (72 * 72 * 72);
    for (out, accent, ball) in [(true, CORAL, outgoing), (false, MINT, "POKE_BALL")] {
        let track = |x: usize| {
            let rise = (x - 16).min(144 - x).min(25) / 2;
            if out { 53 - rise } else { 61 + rise }
        };
        let head = if out { 16 + distance } else { 144 - distance };
        for x in 16..=144 {
            let y = track(x);
            p.rect(x, y - 5, 1, 11, SHADE);
            p.rect(x, y - 4, 1, 9, BLUE);
            p.rect(x, y - 3, 1, 7, NIGHT);
            p.rect(
                x,
                y - 1,
                1,
                3,
                if x.abs_diff(head) < 17 { accent } else { LAKE },
            );
            if x % 8 == 0 {
                p.rect(x, y - 4, 1, 2, ICE);
            }
        }
        for i in 0..5 {
            let dx = (9 + i * 4).min(distance);
            let x = if out { head - dx } else { head + dx };
            p.rect(x - 1, track(x) - 1, 3, 2, accent);
        }
        capture_art::icon(&mut p.pixels, ball, head - 8, track(head) - 8, 16);
    }
}

fn rays(p: &mut Panel, age: usize, ink: Ink) {
    for (dx, dy) in [
        (5, 0),
        (4, 3),
        (3, 4),
        (0, 5),
        (-3, 4),
        (-4, 3),
        (-5, 0),
        (-4, -3),
        (-3, -4),
        (0, -5),
        (3, -4),
        (4, -3),
    ] {
        let distance = (age * 2 + 6) as i32;
        let x = 80 + dx * distance / 5;
        let y = 57 + dy * distance / 5;
        if (4..156).contains(&x) && (20..95).contains(&y) {
            northstar_window::star(p, x as usize, y as usize, ink);
        }
    }
}

pub(super) fn draw(
    p: &mut Panel,
    scene: &Reveal,
    shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) {
    let frame = scene.frame;
    let done = frame == RECEIPT;
    let transit = (TRANSIT..ARRIVAL).contains(&frame);
    let sending = frame < TRANSIT;
    let mon = if sending {
        &scene.outgoing
    } else {
        &scene.incoming
    };
    let accent = if sending { CORAL } else { MINT };
    let title = if done {
        "TRADE COMPLETE".to_owned()
    } else if sending {
        format!("TO {}", scene.trainer)
    } else if transit {
        "LINK CABLE".to_owned()
    } else {
        format!("FROM {}", scene.trainer)
    };
    header(p, &title);
    lake(p, usize::from(frame));
    if transit {
        cable(p, usize::from(frame - TRANSIT), &scene.ball);
    } else {
        pad(p, 80, 82, 37, accent);
        let size = if frame < RECALL || frame >= WELCOME {
            56
        } else if sending {
            56_usize.saturating_sub(usize::from(frame - RECALL) * 2)
        } else {
            usize::from(frame.saturating_sub(OPEN)) * 56 / usize::from(WELCOME - OPEN)
        };
        if (RECALL..RECALL + 24).contains(&frame) {
            rays(p, usize::from(RECALL + 24 - frame), GOLD);
        } else if (OPEN..OPEN + 29).contains(&frame) {
            rays(p, usize::from(frame - OPEN), ICE);
        }
        if size > 0 {
            let bounce = if (WELCOME..WELCOME + 24).contains(&frame) {
                let t = usize::from(frame - WELCOME);
                t * (24 - t) / 24
            } else {
                0
            };
            Portrait {
                id: &mon.frontpic_asset_id,
                shiny: mon.is_shiny,
                center: 80,
                base: 58 + size / 2 - bounce,
                size,
                light: size < 42,
            }
            .draw(p, shell, art, images);
            if mon.is_shiny && size == 56 {
                northstar_window::star(p, 49, 36, GOLD);
                northstar_window::star(p, 110, 60, GOLD);
            }
        }
        if sending && frame >= RECALL || (ARRIVAL..OPEN).contains(&frame) {
            let (ball, top) = if sending {
                (scene.ball.as_str(), 69 - usize::from(frame - RECALL) / 2)
            } else {
                let t = usize::from(frame - ARRIVAL);
                let height = if t < 20 {
                    48 - t * t * 48 / 400
                } else {
                    (t - 20) * (40 - t) / 8
                };
                ("POKE_BALL", 70 - height)
            };
            capture_art::icon(&mut p.pixels, ball, 72, top, 16);
        }
    }
    p.rect(0, 100, 160, 1, if transit { GOLD } else { accent });
    if transit {
        center(
            p,
            80,
            108,
            &fit(&format!("SENDING {}", scene.outgoing.nickname), 25),
            CORAL,
        );
        center(
            p,
            80,
            120,
            &fit(&format!("GETTING {}", scene.incoming.nickname), 25),
            MINT,
        );
    } else {
        let greeting = if sending {
            "GOODBYE,"
        } else if frame < OPEN {
            "HERE COMES"
        } else {
            "WELCOME,"
        };
        center(
            p,
            80,
            106,
            &fit(&format!("{greeting} {}!", mon.nickname), 25),
            PAPER,
        );
        let species = format!("{}  LV{}", mon.species_id, mon.level);
        center(p, 80, 117, &fit(&species, 25), accent);
    }
    if done {
        let received = item(snapshot, mon.held_item.as_deref());
        let trainer = format!("OT {} / {received}", scene.trainer);
        p.label(4, 132, &fit(&trainer, 22), GOLD);
        p.label(145, 132, "A→", MINT);
    } else {
        center(p, 80, 133, "A OR B TO SKIP", SKY);
    }
}
