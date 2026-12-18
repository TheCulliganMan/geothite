//! Lake glass and the angler's field journal. LCD and text clients share labels.
mod basin;
#[cfg(test)]
pub(super) use basin::comparison;

use crystal_core::northstar::Angling;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE, wave};
use super::super::{Visit, scenery};
use super::derby::{Derby, RANKS, REWARDS, ResultCard};
use super::line::{Line, Stage, Tackle};
use super::water::{Habitat, RODS, SURFACE};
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
        View::Local(index) => local(c, v, &f.local, index, records),
        View::Derby => derby(c, v, records, f.class),
        View::Guide(page) => guide(c, v, page),
        View::Fishing | View::Release => {
            let line = f.line.as_ref().expect("fishing page has a line");
            lake(c, v, line, &f.card);
            if matches!(f.view, View::Release) {
                c.0.labels.clear();
                c.frame(2, 94, 156, 36, RED, NIGHT);
                c.center(100, &format!("RELEASE {}?", line.catch().name), GOLD);
                c.center(114, "YOUR RECORD WILL STAY", PAPER);
                c.footer("A RELEASE   B GO BACK");
            }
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

/// Fold each occupied column of the actual portrait onto the display plinth.
/// Transparent margins stay empty, even on very small or split tails.
fn portrait_shadow(
    c: &mut Canvas,
    art: &image::RgbaImage,
    x: i32,
    y: i32,
    size: i32,
    ink: super::super::super::northstar_lcd::Ink,
) {
    if c.0.pixels.is_empty() {
        return;
    }
    let w = art.width() as i32;
    let h = art.height() as i32;
    for i in 0..size {
        let col = (2 * i + 1) * w / (size * 2);
        let depth = (size / 5).clamp(5, 10);
        for row in 0..depth {
            if (h * row / depth..h * (row + 1) / depth)
                .any(|v| art.get_pixel(col as u32, v as u32)[3] != 0)
            {
                c.dot(x + i - size / 2 + (row - depth / 2) / 3, y + row - depth / 2, ink);
            }
        }
    }
}

pub(super) fn local(c: &mut Canvas, v: &Visit, pool: &[String], index: usize, records: &Angling) {
    let name = &pool[index];
    let p = super::water::behavior(name);
    let t = v.time();
    scenery::shore(c, v.sky, t);
    c.header("HERE NOW", &format!("{} OF {}", index + 1, pool.len()));
    c.frame(1, 17, 64, 70, SKY, NAVY);
    if let Some(art) = v.art.portrait(name, false, t / 24) {
        portrait_shadow(c, art, 33, 79, art.width().min(56) as i32, NIGHT);
        c.portrait(art, 33, 78 - wave(t, 32, 2), art.width().min(56) as i32);
    } else {
        c.walker(v.art.get(name, false), 33, 72, 3, 0, t / 24);
    }
    c.frame(66, 17, 93, 70, SEA, NIGHT);
    c.middle(112, 22, name, GOLD);
    c.middle(112, 35, p.name, PAPER);
    if p.depth == SURFACE {
        c.middle(112, 48, "SURFACE ONLY", SKY);
    } else {
        c.middle(112, 48, &format!("DEPTH {}", p.depth), SKY);
    }
    c.middle(112, 61, &format!("LIKES {}", p.lure.name()), MINT);
    c.text(73, 74, "PULL", SKY);
    for i in 0..5 {
        c.rect(104 + i * 9, 75, 7, 5, if i < p.power { GOLD } else { SEA });
    }
    c.frame(1, 88, 158, 41, SEA, NIGHT);
    c.center(93, p.tip, GOLD);
    if let Some(mm) = records.longest.get(name) {
        c.center(105, &format!("RECORD  {mm} MM"), MINT);
    } else {
        c.center(105, "NO LANDING YET", SKY);
    }
    c.center(117, "L/R BROWSE LOCAL CATCHES", PAPER);
    c.footer("A SET LURE + DEPTH B BACK");
}

fn log(c: &mut Canvas, v: &Visit, records: &Angling, selected: usize) {
    c.header("CATCH LOG", &format!("{} KINDS", records.longest.len()));
    c.frame(2, 17, 156, 55, GOLD, NAVY);
    if let Some((name, mm)) = records.longest.iter().nth(selected) {
        if let Some(art) = v.art.portrait(name, false, v.time() / 24) {
            portrait_shadow(c, art, 32, 64, 42, NIGHT);
            c.portrait(art, 32, 63, 42);
        } else {
            c.walker(v.art.get(name, false), 32, 60, 2, 0, v.time() / 14);
        }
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
    c.footer("A HELP  SEL LOCAL  B BACK");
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

pub(super) const HELP: [[&str; 7]; 6] = [
    [
        "FACE WATER ON FOOT",
        "OR FROM YOUR CANOE.",
        "AT AIM SELECT SCOUTS.",
        "L/R AIMS BY HAND.",
        "U/D SETS THE DEPTH.",
        "A CASTS AT THE MARK.",
        "WINTER? DRILL THE ICE.",
    ],
    [
        "AIM NEAR A SILHOUETTE.",
        "UP TO FISH THE SURFACE.",
        "A JIGS FOR ATTENTION.",
        "WAIT THROUGH NIBBLES.",
        "PRESS A AT HOOK NOW!",
        "SELECT WAITS ONE STEP",
        "IN TEXT MODE.",
    ],
    [
        "TAP OR HOLD A TO REEL.",
        "B PAYS OUT SLACK.",
        "LEAN AS THE ARROW",
        "SHOWS TO FIGHT A RUN.",
        "STAY OFF BOTH ENDS",
        "OF THE TENSION BAR.",
        "UP/DOWN SETS DRAG.",
    ],
    [
        "START PAUSES THE LINE.",
        "THEN L/R SETS PACE.",
        "CALM GIVES MORE TIME.",
        "RELEASE A BEFORE RUNS.",
        "EASE DRAG TO LET GO.",
        "FIRM DRAG HAULS FAST",
        "BUT ADDS TENSION.",
    ],
    [
        "LANDED A POKEMON?",
        "A STARTS THE ENCOUNTER.",
        "USE A BALL TO CATCH IT.",
        "B ASKS TO RELEASE IT.",
        "THE GIANT IN THE DEEP",
        "IS ONLY A SIGHTING.",
        "IT NEVER BITES.",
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
    c.header("ROD GUIDE", &format!("{}/{}", page + 1, HELP.len()));
    c.frame(2, 27, 156, 91, GOLD, NIGHT);
    for (i, line) in HELP[page].iter().enumerate() {
        c.center(33 + i as i32 * 11, line, if i == 0 { GOLD } else { PAPER });
    }
    c.footer("L/R TURN   B LOG");
}

pub(super) fn lake(c: &mut Canvas, v: &Visit, line: &Line, card: &ResultCard) {
    let t = if line.paused { line.total } else { v.time() };
    basin::water(c, v, line, t);
    if line.stage == Stage::Landed {
        let hooked = line.catch();
        c.header(&hooked.name, &format!("LV {}", hooked.level));
    } else if line.stage == Stage::Fight && !line.paused {
        // Keep the sky clear for skimmers. The fight cues take the top
        // strip until the landing reveals the species and level.
        c.rect(0, 0, 160, 14, NIGHT);
    } else if line.stage == Stage::Aim && line.has_surface() {
        c.header("SELECT LOCAL", if line.on_surface() { "SURFACE" } else { "UP TO SURFACE" });
    } else {
        let status = if line.shadow && (68..=190).contains(&line.total) {
            "GIANT SIGHTING"
        } else {
            line.water.name()
        };
        c.header(RODS[line.class], status);
    }
    if !line.paused {
        match line.stage {
            Stage::Aim if !line.has_surface() => {
                c.frame(2, 15, 104, 12, SEA, NIGHT);
                c.middle(54, 18, "SELECT LOCAL FISH", MINT);
            }
            Stage::Fight => {
                let (label, color) = if line.tension >= 82 {
                    ("B EASE", RED)
                } else if line.tension <= 16 {
                    ("A REEL", RED)
                } else if line.jumping() {
                    ("JUMP", GOLD)
                } else if line.surging() {
                    ("RUN", RED)
                } else if line.warning() {
                    ("BRACE", GOLD)
                } else if line.perfect && line.age < 47 {
                    ("GREAT!", GOLD)
                } else {
                    ("REEL", MINT)
                };
                c.frame(2, 1, 51, 12, color, NIGHT);
                c.middle(27, 4, label, color);
                c.frame(80, 1, 78, 12, SEA, NIGHT);
                c.middle(119, 4, &format!("DRAG {}", line.drag_name()), SKY);
                c.meter(56, 4, 21, line.stamina, 100, GOLD);
            }
            _ => {}
        }
    }
    c.rect(0, 104, 160, 26, NIGHT);
    c.rect(0, 103, 160, 1, SKY);
    let controls = match line.stage {
        Stage::Aim => {
            let x = line.landing_x();
            if line.on_surface() {
                c.text(4, 108, &format!("X{x:03}  SURFACE"), MINT);
            } else {
                c.text(4, 108, &format!("X{x:03}  DEPTH {:02}", line.y), PAPER);
            }
            c.text(105, 108, &format!("WIND {:+}", line.wind), SKY);
            c.meter(4, 120, 152, line.x, line.reach, GOLD);
            if line.water == Habitat::Ice {
                "A DRILL  L/R AIM U/D DEEP"
            } else {
                "A CAST  L/R AIM U/D DEPTH"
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
            c.center(
                108,
                if line.matched {
                    "FAVORITE LURE"
                } else if line.jig > 0 {
                    "LURE DANCING"
                } else if line.interest > 0 {
                    "FOLLOWING YOUR LURE"
                } else if line.on_surface() {
                    "AIM AT A SURFACE RIPPLE"
                } else if line.has_surface() {
                    "UP TO TARGET THE SURFACE"
                } else {
                    "MOVE TOWARD A SHADOW"
                },
                if line.matched { GOLD } else { PAPER },
            );
            c.text(4, 120, "LURE", GOLD);
            c.meter(34, 121, 122, line.interest, 100, MINT);
            "D-PAD MOVE  A JIG  B OUT"
        }
        Stage::Nibble => {
            c.center(
                108,
                if line.early {
                    "TOO SOON  WAIT FOR HOOK"
                } else {
                    "NIBBLE...  WAIT"
                },
                GOLD,
            );
            let cue = if line.on_surface() { "WATCH THE BAIT" } else { "WATCH THE FLOAT" };
            c.center(120, cue, PAPER);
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
            if line.age < 90 || (line.age / 130) % 2 == 0 {
                "A REEL B SLACK START PAUSE"
            } else {
                "UP FIRM  DOWN LIGHT DRAG"
            }
        }
        Stage::Lost(reason) => {
            c.center(108, reason, RED);
            c.center(120, "THE WATER GOES STILL", SKY);
            "A TRY AGAIN    B TACKLE"
        }
        Stage::Landed => {
            let name = &line.catch().name;
            c.frame(16, 17, 128, 83, GOLD, NIGHT);
            c.center(21, "LANDED!", GOLD);
            for i in 0..9 {
                let d = 27 + i * 3;
                let y = 34 + 5 * i;
                c.line(80 - d, y, 80 - d + 5, y, NAVY);
                c.line(80 + d, y, 80 + d - 5, y, NAVY);
            }
            for (i, (x, y)) in [(34, 40), (46, 67), (120, 45), (125, 73)]
                .into_iter()
                .enumerate()
            {
                c.star(
                    x,
                    y,
                    1 + wave(t + 13 * i as i32, 23, 3),
                    if i % 2 == 0 { GOLD } else { MINT },
                );
            }
            if let Some(art) = v.art.portrait(name, false, t / 25) {
                portrait_shadow(c, art, 80, 81, 48, SEA);
                c.portrait(art, 80, 79 - wave(t, 32, 2), 48);
            } else {
                c.walker(v.art.get(name, false), 80, 76, 2, 0, t / 15);
            }
            c.center(
                88,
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
            "A TRY TO CATCH  B RELEASE"
        }
    };
    c.footer(controls);
    if line.paused {
        c.0.labels.clear();
        c.frame(5, 28, 150, 72, GOLD, NIGHT);
        c.center(34, "LINE PAUSED", GOLD);
        c.center(47, &format!("< PACE  {} >", line.pace.name()), MINT);
        c.center(60, "L/R CHANGE SPEED", SKY);
        c.center(73, "RELEASE A BEFORE RUNS", PAPER);
        c.center(85, "UP/DOWN ADJUST DRAG", PAPER);
        c.footer(if line.stage == Stage::Aim {
            "A RESUME    B TACKLE"
        } else {
            "A RESUME   B CUT LINE"
        });
        return;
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
        if v.text && !matches!(line.stage, Stage::Landed | Stage::Lost(_) | Stage::Aim) {
            c.0.labels.push("SELECT WAIT".into());
        }
    }
}
