//! Each walking souvenir belongs to a partner. Browsing never awards a find.
use crystal_core::models::pokemon::Pokemon;
use crystal_core::northstar::day;
use crystal_core::northstar::weather::Region;
use crystal_core::state::GameState;

use super::super::Visit;
use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY};
use super::memory;

// In the same order as the eight bits in Memories::keepsakes.
pub(super) const PLACES: [(Region, &str, &str); 8] = [
    (Region::River, "FOUND A SHELL", "SAND STILL IN THE RIDGES"),
    (
        Region::Prairie,
        "FOUND A GRASS BRAID",
        "TIED WITH A MILKWEED HAIR",
    ),
    (
        Region::Cities,
        "FOUND A TRAM TOKEN",
        "WORN SMOOTH ON ONE SIDE",
    ),
    (
        Region::Lakes,
        "FOUND A SMOOTH STONE",
        "JUST RIGHT FOR SKIPPING",
    ),
    (Region::Pines, "FOUND A PINE CONE", "A DROP OF PITCH ON TOP"),
    (
        Region::Superior,
        "FOUND A LAKE AGATE",
        "RED BANDS LIKE A SUNSET",
    ),
    (Region::Range, "FOUND A MAGNET", "IT PICKED UP YOUR ZIPPER"),
    (
        Region::Boundary,
        "FOUND A BIRCH CURL",
        "IT FLOATS LIKE A CANOE",
    ),
];

pub(super) fn draw(c: &mut Canvas, state: &GameState, mon: &Pokemon, v: &Visit, offset: usize) {
    let m = memory(state, mon);
    let cursor = (v.sky.region as usize + offset) % PLACES.len();
    let (region, name, detail) = PLACES[cursor];
    let title = mon.nickname.chars().take(12).collect::<String>();
    c.header(&title, &format!("FINDS {}/8", m.keepsakes.count_ones()));
    c.center(17, &format!("< {} >", region.name()), PAPER);
    for (i, &(place, _, _)) in PLACES.iter().enumerate() {
        let x = 13 + 19 * i as i32;
        let edge = if i == cursor { GOLD } else { SEA };
        c.frame(x - 9, 27, 18, 19, edge, NAVY);
        if m.keepsakes & (1 << place as u8) != 0 {
            icon(c, x, 36, place);
        } else {
            c.middle(x, 33, "?", if i == cursor { GOLD } else { SKY });
        }
    }
    let today = day(&state.time);
    if m.keepsakes & (1 << region as u8) != 0 {
        c.center(49, name, GOLD);
        c.center(59, detail, PAPER);
    } else {
        c.center(49, "STILL LOOKING", GOLD);
        c.center(
            59,
            if m.last_walk == today {
                "TRY A WALK HERE TOMORROW"
            } else {
                "LEAD A WALK IN THIS REGION"
            },
            PAPER,
        );
    }
    c.rect(0, 70, 160, 60, NAVY);
    c.text(7, 74, "TOGETHER", MINT);
    c.text(76, 74, "TOTAL", SKY);
    c.text(119, 74, "TODAY", SKY);
    for (i, (activity, total, last)) in [
        ("PETS", m.affection, m.last_pet),
        ("FETCH WINS", m.games, m.last_game),
        ("MEALS", m.meals, m.last_meal),
        ("WALK FINDS", m.discoveries, m.last_walk),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 86 + i as i32 * 11;
        c.text(7, y, activity, PAPER);
        c.text(76, y, &format!("{total:>5}"), PAPER);
        if last == today {
            c.text(119, y, "DONE", MINT);
        } else {
            c.text(119, y, "-", SKY);
        }
    }
    c.footer("L/R MAP U/D TEAM A HERE B");
}

fn icon(c: &mut Canvas, x: i32, y: i32, place: Region) {
    match place {
        Region::River => {
            for i in -2..=2 {
                c.oval(x + i * 2, y - 2 + i * i / 2, 2, 3, PAPER);
                c.line(x, y + 4, x + i * 2, y + i * i / 2 - 3, RED);
            }
            c.rect(x - 2, y + 4, 5, 2, GOLD);
        }
        Region::Prairie => {
            for i in 0..4 {
                let top = y - 6 + i * 3;
                c.line(x - 3, top, x + 1, top + 3, GOLD);
                c.line(x + 3, top, x - 1, top + 3, MINT);
            }
            c.rect(x - 2, y + 4, 5, 1, PAPER);
        }
        Region::Cities => {
            c.oval(x, y, 6, 6, GOLD);
            c.oval(x, y, 5, 5, NAVY);
            c.oval(x, y, 4, 4, GOLD);
            c.rect(x - 2, y - 2, 5, 2, NIGHT);
            c.rect(x, y, 1, 3, NIGHT);
        }
        Region::Lakes => {
            c.oval(x, y + 1, 6, 4, SEA);
            c.oval(x, y, 5, 3, SKY);
            c.rect(x - 3, y - 1, 4, 1, PAPER);
        }
        Region::Pines => {
            c.oval(x, y, 4, 6, [157, 86, 44]);
            for j in -1..=1 {
                for i in -1..=1 {
                    c.rect(x + i * 3 - 1, y + j * 3 + i * i, 2, 1, GOLD);
                }
            }
            c.line(x, y - 5, x + 3, y - 7, MINT);
        }
        Region::Superior => {
            for (r, ink) in [RED, PAPER, RED, GOLD, PAPER, RED].into_iter().enumerate() {
                let size = 6 - r as i32;
                c.oval(x, y, size, size - 1, ink);
            }
        }
        Region::Range => {
            c.oval(x, y + 1, 5, 5, RED);
            c.rect(x - 5, y - 3, 11, 6, RED);
            c.rect(x - 2, y - 4, 5, 7, NAVY);
            for dx in [-5, 3] {
                c.rect(x + dx, y - 5, 3, 3, PAPER);
            }
        }
        Region::Boundary => {
            for i in -1..=1 {
                c.line(x - 4, y + 3 + i, x + 4, y - 3 + i, PAPER);
            }
            c.oval(x - 4, y + 3, 2, 2, GOLD);
            c.oval(x + 4, y - 3, 2, 2, PAPER);
            c.dot(x - 4, y + 3, NIGHT);
            c.dot(x + 4, y - 3, NIGHT);
        }
    }
}
