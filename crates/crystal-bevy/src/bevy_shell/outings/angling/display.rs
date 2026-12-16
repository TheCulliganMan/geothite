//! Lake glass and the angler's field journal. LCD and text clients share labels.
mod basin;

use crystal_core::northstar::Angling;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE, wave};
use super::super::{Visit, scenery};
use super::derby::{Derby, RANKS, REWARDS, ResultCard};
use super::line::{Line, Stage, Tackle};
use super::water::{Habitat, RODS};
use super::{BevyRuntimeShell, Fishing, View};

pub(super) fn draw(c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit, f: &Fishing) {
    let state = shell.shell.session().state();
    let records = &state.northstar.fishing;
    match f.view {
        View::Tackle => {
            let berries = shell
                .runtime
                .data()
                .item("BERRY")
                .map_or(0, |it| state.bag.quantity(it));
            tackle(c, f, v, records, berries);
        }
        View::Log => log(c, v, records, f.record),
        View::Derby => derby(c, v, records, f.class),
        View::Guide(page) => guide(c, v, page),
        View::Fishing => {
            let line = f.line.as_ref().expect("fishing page has a line");
            lake(c, v, line, &f.card);
        }
    }
}

fn tackle(c: &mut Canvas, f: &Fishing, v: &Visit, records: &Angling, berries: u16) {
    let t = v.time();
    scenery::shore(c, v.sky, t);
    let spot = f.site.unwrap_or(Habitat::Lake);
    if spot == Habitat::Ice {
        basin::hut(c, 22, 67, t);
    }
    scenery::air(c, v.sky, t);
    c.header("FISHING", v.sky.region.name());
    let kit = Tackle::ALL[f.tackle];
    c.frame(4, 17, 72, 13, SKY, NIGHT);
    c.middle(
        40,
        20,
        if f.site.is_ok() {
            spot.name()
        } else {
            "TACKLE"
        },
        PAPER,
    );
    c.frame(96, 16, 59, 47, GOLD, NIGHT);
    c.rect(100, 20, 51, 39, NAVY);
    for i in 0..5 {
        c.rect(104 + 9 * i, 23, 1, 33, SEA);
    }
    c.line(125, 18, 125, 31, MINT);
    basin::lure(c, 125, 37 + wave(t, 24, 2), kit, 2);
    c.star(105, 28, 2, SKY);
    c.star(144, 50, 1 + wave(t, 24, 2), GOLD);
    c.frame(1, 65, 158, 64, SEA, NIGHT);
    let rod = f.rods.get(f.rod).map_or("NO ROD", |r| RODS[r.class]);
    c.text(7, 70, "L/R", SKY);
    c.text(37, 70, rod, PAPER);
    c.text(7, 82, "U/D", SKY);
    c.text(37, 82, kit.name(), GOLD);
    if kit == Tackle::Berry {
        c.text(99, 82, &format!("X{berries}"), MINT);
    }
    if kit.needed() > records.landed {
        c.center(94, &format!("LAND {} TO UNLOCK", kit.needed()), RED);
    } else {
        c.center(94, kit.tip(), MINT);
    }
    c.rect(6, 104, 148, 1, SEA);
    if let Err(err) = f.site {
        c.center(108, err, GOLD);
    } else {
        c.center(
            108,
            if spot == Habitat::Ice {
                "A CHOOSE AN ICE HOLE"
            } else {
                "A AIM YOUR CAST"
            },
            PAPER,
        );
    }
    c.center(119, "SELECT LOG   START DERBY", SKY);
    c.footer("A FISH   B BACK");
}

fn log(c: &mut Canvas, v: &Visit, records: &Angling, selected: usize) {
    c.header("CATCH LOG", &format!("{} KINDS", records.longest.len()));
    c.frame(2, 17, 156, 55, GOLD, NAVY);
    if let Some((name, mm)) = records.longest.iter().nth(selected) {
        c.oval(32, 60, 21, 4, NIGHT);
        c.walker(v.art.get(name, false), 32, 60, 2, 0, v.time() / 14);
        c.middle(104, 24, name, GOLD);
        c.middle(104, 36, &format!("{mm} MM"), PAPER);
        c.middle(104, 48, "BEST LENGTH", SKY);
        c.middle(
            104,
            59,
            &format!("{}/{}", selected + 1, records.longest.len()),
            MINT,
        );
    } else {
        c.center(34, "NO ENTRIES YET", GOLD);
        c.center(50, "LAND ONE TO RECORD IT", PAPER);
    }
    for (i, (title, count)) in [
        ("LANDED", records.landed),
        ("LOST", records.missed),
        ("CLEAN", records.clean_landings),
        ("ICE HOLE", records.through_ice),
    ]
    .into_iter()
    .enumerate()
    {
        c.text(10, 76 + i as i32 * 10, title, SKY);
        c.text(91, 76 + i as i32 * 10, &format!("{count:>10}"), PAPER);
    }
    c.center(
        119,
        if records.saw_current {
            "A GIANT SWAM UPSTREAM"
        } else {
            "L/R TURN PAGES"
        },
        MINT,
    );
    c.footer("A HOW TO FISH   B TACKLE");
}

fn derby(c: &mut Canvas, v: &Visit, records: &Angling, class: usize) {
    let derby = Derby::at(records, class);
    let score = records.derby_best[class];
    let rank = derby.rank(score);
    c.header("DERBY", RODS[class]);
    c.rect(0, 14, 160, 16, NAVY);
    c.center(18, "NEW RIVALS EACH SUNDAY", SKY);
    for (line, (i, &(name, target))) in derby.targets.iter().enumerate().rev().enumerate() {
        let y = 32 + line as i32 * 18;
        let color = [RED, SKY, GOLD][i];
        let face = if rank > i { SEA } else { NAVY };
        c.frame(2, y, 156, 17, color, face);
        c.star(11, y + 8, 4, color);
        if rank > i {
            c.star(11, y + 8, 1 + wave(v.time(), 25, 1), WHITE);
        }
        c.text(20, y + 5, name, PAPER);
        c.text(53, y + 5, &target.to_string(), color);
        c.text(86, y + 5, REWARDS[i].1, PAPER);
    }
    c.center(90, &format!("YOU {score:03}   {}", RANKS[rank]), MINT);
    c.center(
        101,
        &format!(
            "B{}  S{}  G{}",
            records.medals[0], records.medals[1], records.medals[2]
        ),
        GOLD,
    );
    let waiting = records.pending.iter().copied().map(u32::from).sum::<u32>();
    c.center(115, &format!("AWARDS WAITING {waiting}"), PAPER);
    c.footer("L/R CLASS A CLAIM B BACK");
}

const HELP: [[&str; 7]; 4] = [
    [
        "FACE WATER ON FOOT",
        "OR FROM YOUR CANOE.",
        "PICK A ROD AND LURE.",
        "A OPENS THE RANGE.",
        "U/D SETS THE DEPTH.",
        "A CASTS AT THE MARK.",
        "WINTER? DRILL THE ICE.",
    ],
    [
        "MOVE THE LURE CLOSE",
        "TO A SWIMMING SHADOW.",
        "A JIGS FOR ATTENTION.",
        "WAIT THROUGH NIBBLES.",
        "PRESS A AT HOOK NOW!",
        "SELECT WAITS ONE STEP",
        "IN TEXT MODE.",
    ],
    [
        "TAP A TO REEL IN.",
        "B PAYS OUT SLACK.",
        "LEAN AS THE ARROW",
        "SHOWS TO FIGHT A RUN.",
        "STAY OFF BOTH ENDS",
        "OF THE TENSION BAR.",
        "START PAUSES THE FIGHT.",
    ],
    [
        "ALL LANDINGS COUNT.",
        "ONE CUP PER ROD.",
        "SCORE FOR SIZE, AIM,",
        "QUICK HOOKS AND CLEAN",
        "LINES. TIES WIN.",
        "CLAIM PODIUM PRIZES",
        "AT THE DERBY BOOTH.",
    ],
];

fn guide(c: &mut Canvas, v: &Visit, page: usize) {
    scenery::shore(c, v.sky, v.time());
    c.header("ROD GUIDE", &format!("{}/4", page + 1));
    c.frame(2, 27, 156, 91, GOLD, NIGHT);
    for (i, line) in HELP[page].iter().enumerate() {
        c.center(33 + i as i32 * 11, line, if i == 0 { GOLD } else { PAPER });
    }
    c.footer("L/R TURN   B TACKLE");
}

pub(super) fn lake(c: &mut Canvas, v: &Visit, line: &Line, card: &ResultCard) {
    let t = if line.paused { line.total } else { v.time() };
    basin::water(c, v, line, t);
    let mut status = line.water.name().to_string();
    if line.shadow && (68..=190).contains(&line.total) {
        status = "A GIANT BELOW".into();
    }
    c.header(RODS[line.class], &status);
    c.rect(0, 104, 160, 26, NIGHT);
    c.rect(0, 103, 160, 1, SKY);
    let controls = match line.stage {
        Stage::Aim => {
            let x = line.landing_x();
            c.text(4, 108, &format!("X{x:03}  DEPTH {:02}", line.y), PAPER);
            c.text(105, 108, &format!("WIND {:+}", line.wind), SKY);
            c.meter(4, 120, 152, line.x, line.reach, GOLD);
            if line.water == Habitat::Ice {
                "U/D DEPTH  A DRILL B BACK"
            } else {
                "U/D DEPTH  A CAST  B BACK"
            }
        }
        Stage::Flight => {
            c.center(
                108,
                if line.water == Habitat::Ice {
                    "CUTTING THE ICE"
                } else {
                    "LINE IN THE AIR"
                },
                SKY,
            );
            c.center(120, &format!("{} AT {}", line.tackle.name(), line.x), PAPER);
            "SELECT WAIT  START PAUSE"
        }
        Stage::Drift => {
            c.center(108, "MOVE TOWARD A SHADOW", PAPER);
            c.text(4, 120, "LURE", GOLD);
            c.meter(34, 121, 122, line.interest, 100, MINT);
            "D-PAD MOVE  A JIG  B OUT"
        }
        Stage::Nibble => {
            c.center(108, "NIBBLE...  WAIT", GOLD);
            c.center(120, "WATCH THE FLOAT", PAPER);
            "SELECT WAIT   START PAUSE"
        }
        Stage::Strike => {
            c.center(108, "HOOK NOW!", WHITE);
            c.meter(4, 120, 152, line.window - line.age, line.window, RED);
            "A HOOK  B RELEASE"
        }
        Stage::Fight => {
            let side = if line.pull_left() { "RIGHT" } else { "LEFT" };
            c.text(
                4,
                108,
                &format!("LEAN {side}"),
                if line.counter > 0 { MINT } else { GOLD },
            );
            c.text(
                78,
                108,
                &format!("LINE {:02}M", (line.distance.max(1) + 4) / 5),
                PAPER,
            );
            c.text(
                4,
                120,
                &format!("{:02}", line.tension),
                if line.clean { MINT } else { RED },
            );
            c.rect(23, 120, 132, 7, SEA);
            c.rect(24, 121, 19, 5, RED);
            c.rect(135, 121, 19, 5, RED);
            c.rect(43, 121, 92, 5, MINT);
            c.rect(23 + line.tension * 128 / 100, 119, 4, 9, NIGHT);
            c.rect(24 + line.tension * 128 / 100, 119, 2, 9, WHITE);
            "A REEL B SLACK START PAUSE"
        }
        Stage::Lost(reason) => {
            c.center(108, reason, RED);
            c.center(120, "THE WATER GOES STILL", SKY);
            "A TRY AGAIN    B TACKLE"
        }
        Stage::Landed => {
            let name = &line.catch().name;
            c.frame(16, 22, 128, 75, GOLD, NIGHT);
            c.center(28, name, GOLD);
            c.oval(80, 73, 20, 3, SEA);
            c.walker(v.art.get(name, false), 80, 73, 2, 0, t / 15);
            c.center(
                82,
                &format!("{} MM   {} PTS", line.length(), line.score()),
                PAPER,
            );
            c.center(
                108,
                if card.personal_best {
                    "NEW LENGTH RECORD"
                } else {
                    "LANDED"
                },
                MINT,
            );
            let medal = card.medal.map_or("SCORE LOGGED".into(), |i| {
                format!("{} PRIZE AT DERBY", RANKS[i])
            });
            c.center(120, &medal, GOLD);
            "A BATTLE   B RELEASE"
        }
    };
    c.footer(controls);
    if line.paused {
        c.frame(9, 30, 142, 66, GOLD, NIGHT);
        c.center(37, "LINE PAUSED", GOLD);
        c.center(51, "WAIT FOR HOOK NOW", SKY);
        c.center(63, "LEAN AGAINST THE PULL", PAPER);
        c.center(75, "KEEP TENSION IN GREEN", PAPER);
        c.footer("A RESUME   B CUT LINE");
    }
    if c.0.pixels.is_empty() {
        match line.stage {
            Stage::Aim | Stage::Drift => {
                for i in 0..3 {
                    let (_, x, y, _) = line.swimmer(i);
                    c.0.labels.push(format!("SHADOW {}  X{x} Y{y}", i + 1));
                }
                c.0.labels.push(format!(
                    "LURE X{} Y{}  INTEREST {}",
                    line.x, line.y, line.interest
                ));
            }
            Stage::Strike => {
                c.0.labels
                    .push(format!("{} FRAMES LEFT", line.window - line.age))
            }
            Stage::Fight => {
                c.0.labels
                    .push(format!("TENSION {}  REST {}", line.tension, line.stamina))
            }
            _ => {}
        }
        if v.text {
            c.0.labels.push("SELECT WAIT".into());
        }
    }
}
