use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NIGHT, PAPER, RED, SKY, mix, wave};
use super::super::{Visit, scenery};
use super::habits::{Habit, signature, temperament};

// Two rows of teammates fit between the water and the campfire. Keep the
// back row and tent on boards instead of standing knee-deep in the lake.
fn landing(c: &mut Canvas) {
    c.rect(4, 77, 119, 19, NIGHT);
    for i in 0..4 {
        let y = 78 + i * 4;
        c.rect(5, y, 117, 3, [134, 77, 60]);
        c.rect(5, y, 117, 1, [203, 138, 84]);
        for x in [8, 45, 83, 119] {
            c.dot(x, y + 1, NIGHT);
        }
    }
    for x in [6, 82, 122] {
        c.rect(x - 2, 72, 5, 9, NIGHT);
        c.rect(x - 1, 73, 3, 8, [134, 77, 60]);
        c.oval(x, 72, 2, 1, GOLD);
    }
}

fn tent(c: &mut Canvas, x: i32, y: i32) {
    c.oval(x, y, 25, 4, NIGHT);
    for j in 0..21 {
        let w = 2 + j * 3 / 4;
        c.rect(x - w - 5, y - 21 + j, w * 2 + 12, 1, NIGHT);
        c.rect(x - w - 4, y - 21 + j, w * 2 + 9, 1, [161, 55, 56]);
        c.rect(x - w - 4, y - 21 + j, w + 3, 1, [230, 102, 60]);
        c.rect(x - 1, y - 21 + j, w, 1, [193, 67, 47]);
        if j > 5 {
            c.rect(x - 7 - (j - 5) / 2, y - 21 + j, 1 + j - 5, 1, [35, 33, 60]);
        }
    }
    c.line(x - 8, y - 22, x - 23, y - 1, GOLD);
    c.line(x - 8, y - 22, x + 5, y - 1, GOLD);
    c.rect(x - 9, y - 23, 12, 2, PAPER);
    c.line(x + 4, y - 22, x + 26, y, PAPER);
    c.rect(x + 24, y - 3, 2, 5, NIGHT);
    c.rect(x + 9, y - 11, 6, 6, GOLD);
    c.rect(x + 11, y - 11, 1, 6, NIGHT);
    c.rect(x + 9, y - 8, 6, 1, NIGHT);
}

pub(super) fn fire(c: &mut Canvas, x: i32, y: i32, t: i32, boost: bool) {
    c.oval(x, y, 12, 4, [98, 66, 68]);
    c.oval(x, y, 9, 2, NIGHT);
    for a in [-1, 1] {
        c.line(x + a * 6, y - 2, x - a * 6, y + 2, [182, 85, 44]);
        c.oval(x + a * 6, y + 2, 2, 1, GOLD);
    }
    for i in -3i32..=3 {
        let h = 10 - i.abs() * 2 + wave(t + i * 12, 11, 4) + if boost { 4 } else { 0 };
        c.rect(x + i * 2 - 1, y - h, 3, h, RED);
        c.rect(x + i * 2, y - h + 2, 2, h - 3, GOLD);
        c.rect(x + i * 2, y - h / 2, 2, h / 2, PAPER);
    }
    for i in 0..4 {
        let j = (t / 2 + 7 * i) % 22;
        c.dot(
            x + wave(t + i * 16, 14, 9) - 4,
            y - 8 - j,
            if j < 12 { GOLD } else { RED },
        );
    }
}

pub(super) fn draw(c: &mut Canvas, state: &GameState, v: &Visit) {
    let t = v.time();
    scenery::shore(c, v.sky, t);
    landing(c);
    tent(c, 30, 83);
    let crew = &state.storage.party.pokemon;
    let warmth = crew
        .iter()
        .flatten()
        .any(|p| !p.is_egg && p.hp > 0 && signature(&p.species.id).0 == Habit::Heat);
    let lit = warmth || !v.sky.weather.wet();
    if lit {
        fire(c, 80, 100, t, warmth);
    } else {
        c.oval(80, 100, 9, 3, NIGHT);
        c.oval(80, 98, 8, 2, SKY);
    }
    let visitor = v
        .visitor
        .as_ref()
        .filter(|_| v.text || v.reduced || t % 650 > 260 || state.northstar.meals > 0);
    if let Some(species) = visitor {
        let x = 16 + wave(t, 82, 19);
        c.oval(x, 58, 8, 1, NIGHT);
        let facing = if t % 164 < 82 { 3 } else { 2 };
        c.walker(v.art.get(species, false), x, 58, 1, facing, t / 11);
        c.star(x + 7, 40, 2, MINT);
    }
    let mut actors = Vec::new();
    for (i, mon) in crew.iter().enumerate() {
        let Some(mon) = mon else { continue };
        let habit = signature(&mon.species.id).0;
        let time = t + temperament(mon) as i32 * 37;
        let (anchor, base) = [
            (48, 110),
            (110, 110),
            (18, 110),
            (140, 110),
            (63, 88),
            (103, 88),
        ][i];
        let moving = !mon.is_egg && mon.hp > 0;
        let stride = time % 260;
        let wandering = moving && stride < 184;
        let shift = if moving {
            wave(stride.min(184), 46, 12) - 6
        } else {
            0
        };
        let mut x = anchor + shift;
        let mut y = base;
        let facing = if !wandering {
            0
        } else if stride % 92 < 46 {
            3
        } else {
            2
        };
        if moving {
            match habit {
                Habit::Heat if i < 2 => x = if i == 0 { 58 } else { 102 },
                Habit::Swim if !v.sky.frozen() => {
                    y = 65 + wave(time, 65, 4);
                    x = 52 + i as i32 * 18 + shift / 4;
                    c.oval(x, y, 10, 2, SKY);
                    c.oval(x, y, 8, 1, [47, 94, 137]);
                }
                Habit::Dance | Habit::Play => y -= wave(time, 15, 5),
                Habit::Glow => {
                    c.star(x + 8, y - 13, 2, mix(MINT, GOLD, wave(t, 12, 4), 4));
                }
                Habit::Sing if time % 150 < 90 => {
                    c.oval(x + 8, y - 17, 2, 1, PAPER);
                    c.rect(x + 9, y - 22, 1, 5, PAPER);
                    c.rect(x + 10, y - 22, 3, 2, PAPER);
                }
                Habit::Dig => {
                    c.oval(x + 7, y - 1, 5, 2, [139, 77, 53]);
                    y += wave(time, 40, 4);
                }
                Habit::Cook => {
                    c.rect(x + 4, y - 3, 8, 3, NIGHT);
                    c.rect(x + 4, y - 4, 8, 1, GOLD);
                }
                _ => {}
            }
        }
        actors.push((y, x, i, mon, facing, if wandering { time / 9 } else { 0 }));
    }
    actors.sort_by_key(|row| row.0);
    let mut cursor = None;
    for (y, x, i, mon, facing, step) in actors {
        c.oval(x, y, 9, 2, if i == v.partner { GOLD } else { NIGHT });
        c.walker(v.art.partner(mon), x, y, 1, facing, step);
        if i == v.partner {
            cursor = Some((x, y));
        }
    }
    scenery::air(c, v.sky, t);
    if let Some((x, y)) = cursor {
        let top = y - 22 - wave(t, 22, 2);
        for j in 0..4 {
            c.rect(x - 4 + j, top + j, 9 - 2 * j, 2, NIGHT);
            c.rect(x - 3 + j, top + j, 7 - 2 * j, 1, GOLD);
        }
    }
    c.header("LAKE CAMP", v.sky.weather.name());
    if let Some(guest) = visitor {
        let guest = guest.chars().take(12).collect::<String>();
        let label = format!("{guest} IS VISITING");
        c.frame(3, 17, 8 + label.len() as i32 * 6, 13, MINT, NIGHT);
        c.text(7, 20, &label, MINT);
    }
    c.rect(0, 116, 160, 14, NIGHT);
    if let Some(p) = &crew[v.partner] {
        let name = p.nickname.chars().take(11).collect::<String>();
        c.center(119, &format!("< {name} >  A HELLO"), GOLD);
    }
    c.footer("START COOK SEL PHOTO B OUT");
}
