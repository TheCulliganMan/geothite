//! Busy fair hours and stationary spectator groups. The physical map is already
//! at the byte-sized 255-actor capacity. Extend the actual visitors' attendance
//! instead of inventing decorative or unreachable people.
use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use serde_json::json;

use crate::grand_marais_modpack::authoring::refresh_event_section;
use crate::{GameDataSet, MapModule};

// Retain early judging, matinee, evening and final-light guests at different
// hours. Families with young children go home before the late midway crowd.
const SHIFT_ONLY: &[u16] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 28, 48, 60, 66, 86, 88, 89, 97, 115, 141, 148,
];
const EARLY_HOME: &[u16] = &[
    10, 11, 16, 25, 26, 34, 40, 41, 42, 81, 83, 85, 99, 104, 109, 110, 111, 112, 124, 125,
];
type Placement = (
    u16,
    [u16; 2],
    [u16; 2],
    &'static str,
    &'static [&'static str],
);

// Keep the original coordinates as validation witnesses; new stationary guests
// are grouped around real food queues, the wheel, picnic tables, the outside
// of the show ring, prize desk and the Gate 5 arrival plaza.
const PLACEMENTS: &[Placement] = &[
    (
        13,
        [30, 10],
        [9, 15],
        "UP",
        &[
            "My TOTLIT isn't",
            "afraid of heights.",
            "I'm the one",
            "holding its hand.",
        ],
    ),
    (
        14,
        [33, 10],
        [5, 15],
        "UP",
        &[
            "At the top of",
            "the wheel you can",
            "see all the fair.",
            "Take a photo!",
        ],
    ),
    (
        22,
        [63, 16],
        [74, 15],
        "UP",
        &[
            "Root beer floats",
            "and a CHISLET.",
            "That's my plan",
            "for the afternoon.",
        ],
    ),
    (
        24,
        [75, 16],
        [82, 15],
        "UP",
        &[
            "CIDER or pickles?",
            "My PAILBARON would",
            "rather have both.",
        ],
    ),
    (
        29,
        [30, 30],
        [83, 14],
        "LEFT",
        &[
            "We split a pail",
            "of cookies. Now",
            "we need a pail",
            "of milk too.",
        ],
    ),
    (
        31,
        [39, 30],
        [61, 15],
        "UP",
        &[
            "Turn every ear",
            "gold for a prize.",
            "Try CORN ROAST",
            "at the counter.",
        ],
    ),
    (
        33,
        [42, 50],
        [30, 44],
        "DOWN",
        &[
            "The 4-H kids",
            "have worked hard.",
            "Watch how they",
            "lead an OATLET.",
        ],
    ),
    (
        35,
        [48, 50],
        [33, 44],
        "DOWN",
        &[
            "My cousin's up",
            "after the next",
            "pair. We came",
            "from MANKATO.",
        ],
    ),
    (
        36,
        [51, 50],
        [36, 44],
        "DOWN",
        &[
            "I hope she wins",
            "a BLUE RIBBON.",
            "She brushed that",
            "coat all summer!",
        ],
    ),
    (
        37,
        [60, 50],
        [62, 17],
        "UP",
        &[
            "Don't scorch the",
            "corn! My PIPCORN",
            "knows how fast",
            "heat can rise.",
        ],
    ),
    (
        38,
        [63, 50],
        [86, 14],
        "UP",
        &[
            "Kettle corn's",
            "sweet and salty.",
            "That's why I",
            "bought two bags.",
        ],
    ),
    (
        43,
        [48, 56],
        [37, 45],
        "LEFT",
        &[
            "The judge watches",
            "their turns.",
            "Every little",
            "step counts.",
        ],
    ),
    (
        44,
        [51, 56],
        [76, 17],
        "LEFT",
        &[
            "My niece wants",
            "an ice cream.",
            "We'll eat by",
            "the picnic tables.",
        ],
    ),
    (
        53,
        [69, 13],
        [70, 14],
        "UP",
        &[
            "A CURDLET next",
            "to the cheese",
            "bought some milk.",
            "Quite appropriate.",
        ],
    ),
    (
        56,
        [78, 13],
        [80, 14],
        "UP",
        &[
            "If you eat one",
            "cookie per stand,",
            "it is still one",
            "fair, not eight.",
        ],
    ),
    (
        71,
        [15, 26],
        [8, 17],
        "UP",
        &[
            "I bought two",
            "tickets. My kid",
            "wants the car",
            "with blue trim.",
        ],
    ),
    (
        78,
        [68, 28],
        [58, 30],
        "RIGHT",
        &["Every table's", "full but this one.", "Pull up a seat!"],
    ),
    (
        100,
        [34, 43],
        [63, 29],
        "DOWN",
        &[
            "Four napkins,",
            "four corn dogs.",
            "Now who ordered",
            "the pickle?",
        ],
    ),
    (
        101,
        [37, 43],
        [64, 30],
        "RIGHT",
        &[
            "I saved a seat",
            "for my grandpa.",
            "He remembers the",
            "old dairy barn.",
        ],
    ),
    (
        102,
        [40, 43],
        [70, 30],
        "LEFT",
        &[
            "My RICELING loves",
            "the wild rice",
            "cakes. Good picnic",
            "food!",
        ],
    ),
    (
        103,
        [43, 43],
        [74, 29],
        "DOWN",
        &[
            "The best part?",
            "A milkshake and",
            "a rest between",
            "the big rides.",
        ],
    ),
    (
        121,
        [36, 59],
        [29, 44],
        "DOWN",
        &[
            "We practiced in",
            "the yard at home.",
            "Now the whole",
            "crowd is watching!",
        ],
    ),
    (
        122,
        [39, 59],
        [34, 45],
        "DOWN",
        &[
            "That's my big",
            "brother! See the",
            "green club shirt?",
            "He made it.",
        ],
    ),
    (
        130,
        [15, 65],
        [22, 67],
        "UP",
        &["Save room for", "the RARE CANDY", "from the prize", "desk."],
    ),
    (
        132,
        [24, 65],
        [24, 67],
        "UP",
        &[
            "My sister has",
            "three old stamps.",
            "I'm going for",
            "the BLUE RIBBON!",
        ],
    ),
    (
        133,
        [27, 65],
        [25, 67],
        "LEFT",
        &[
            "The ribbon desk",
            "is right up there.",
            "Did you finish",
            "all the games?",
        ],
    ),
    (
        134,
        [30, 65],
        [28, 67],
        "LEFT",
        &[
            "My team has been",
            "so good today.",
            "That prize is",
            "for all of them.",
        ],
    ),
    (
        138,
        [30, 68],
        [82, 67],
        "UP",
        &[
            "Mum says we'll",
            "start with the",
            "wheel, then meet",
            "here for dinner.",
        ],
    ),
    (
        140,
        [48, 68],
        [84, 67],
        "UP",
        &[
            "We just came in",
            "at GATE 5.",
            "Follow the brick",
            "road to the fair.",
        ],
    ),
    (
        143,
        [70, 62],
        [86, 67],
        "LEFT",
        &[
            "My grandpa can",
            "smell the corn.",
            "He always knows",
            "which way to go.",
        ],
    ),
    (
        144,
        [73, 62],
        [87, 68],
        "UP",
        &[
            "We're meeting",
            "our cousins here.",
            "Keep the gate",
            "clear for them.",
        ],
    ),
];

fn return_lines(number: u16) -> &'static [&'static str] {
    match number {
        13 => &["You won a battle!", "Now try the wheel."],
        14 => &["The show was fun.", "Now up we go!"],
        22 => &["I hear the cookie", "kid put up a fight"],
        24 => &["A prize and", "a pickle. Nice!"],
        29 => &["Now for a cookie.", "Battling is hard!"],
        31 => &["Take a break here.", "Gold corn awaits."],
        33 => &["What a fine turn.", "The crowd cheered!"],
        35 => &["Good match!", "That kid is tough!"],
        36 => &["We saw the garden", "and came to cheer."],
        37 => &["Got your candy?", "Try the corn too."],
        38 => &["The apple stall", "looked good too."],
        43 => &["What a battle!", "Everyone watched."],
        44 => &["The barn was fun.", "Now for ice cream."],
        53 => &["The baker's team", "is pretty good!"],
        56 => &["Sis found a roll.", "Time for cookies."],
        71 => &["One more ride!", "My treat this time"],
        78 => &["Rest your team.", "You earned it."],
        100 => &["The games wore", "out the kids!"],
        101 => &["Good picnic match!", "Sit for a while."],
        102 => &["The apple grower", "had tasty samples."],
        103 => &["The dairy show", "was my favorite."],
        121 => &["The barn's open.", "We came to cheer."],
        122 => &["That was quite", "a show! Well done."],
        130 => &["We saw the match.", "Now for our prize."],
        132 => &["The kids cheered.", "What a nice day."],
        133 => &["My teacher won!", "Back to the desk."],
        134 => &["My team was great", "at the barn."],
        138 => &["The cousins got", "their prizes too."],
        140 => &["You got the stamp", "prize! Good job."],
        143 => &["Your ring battle", "got quite a cheer!"],
        144 => &["We saw a match.", "The kids loved it."],
        _ => &["What a fair!", "See you next year."],
    }
}
fn floor(data: &GameDataSet, room: &MapModule, [x, y]: [u16; 2]) -> bool {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return false;
    }
    let Some(&block) = room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))
    else {
        return false;
    };
    data.tilesets
        .get(&room.attributes.tileset_name)
        .and_then(|sheet| sheet.collision.get(&format!("{block:02x}")))
        .and_then(|c| c.get(usize::from(y % 2 * 2 + x % 2)))
        .is_some_and(|kind| kind == "FLOOR")
}

fn patrol_tiles(room: &MapModule) -> BTreeSet<[u16; 2]> {
    let mut patrol = BTreeSet::new();
    for guest in &room.objects {
        if !guest
            .spritemovedata
            .starts_with("SPRITEMOVEDATA_PATROL_CLOCKWISE")
        {
            continue;
        }
        let right = guest.x + guest.move_range_x;
        let bottom = guest.y + guest.move_range_y;
        for y in guest.y..=bottom {
            for x in guest.x..=right {
                if x == guest.x || x == right || y == guest.y || y == bottom {
                    patrol.insert([x, y]);
                }
            }
        }
    }
    patrol
}

pub(super) fn install(data: &GameDataSet, room: &mut MapModule) -> Result<()> {
    ensure!(
        room.objects.len() == usize::from(u8::MAX),
        "Fair actor capacity"
    );
    let mut scheduled = 0;
    for guest in &mut room.objects {
        let Some(number) = guest
            .script
            .strip_prefix("MnFairMazeGuest")
            .and_then(|id| id.parse::<u16>().ok())
        else {
            continue;
        };
        if guest.hram_x < 0 || guest.hram_y < 0 {
            continue;
        }
        ensure!(
            guest.object_type == "OBJECTTYPE_SCRIPT"
                && guest.event_flag == "-1"
                && (6..24).contains(&guest.hram_x)
                && guest.hram_x < guest.hram_y
                && guest.hram_y < 24,
            "Unexpected scheduled fair visitor {}",
            guest.script
        );
        scheduled += 1;
        if !SHIFT_ONLY.contains(&number) {
            guest.hram_x = 6;
            guest.hram_y = if EARLY_HOME.contains(&number) { 20 } else { 23 };
        }
    }
    ensure!(
        scheduled == 113,
        "Fair visitor schedule census: {scheduled}"
    );

    let patrol = patrol_tiles(room);
    let mut bodies = room
        .objects
        .iter()
        .map(|o| [o.x, o.y])
        .collect::<BTreeSet<_>>();
    ensure!(
        bodies.len() == room.objects.len() && bodies.iter().all(|&pos| floor(data, room, pos)),
        "Fair starting actor geometry"
    );
    let reserved = room
        .events
        .warps
        .iter()
        .map(|w| [w.x, w.y])
        .chain(room.events.coord_events.iter().map(|w| [w.x, w.y]))
        .chain(room.events.bg_events.iter().map(|w| [w.x, w.y]))
        .collect::<BTreeSet<_>>();
    for &(number, previous, next, direction, lines) in PLACEMENTS {
        let id = format!("MnFairMazeGuest{number:03}");
        let text = format!("{id}Text");
        let visit = format!("{id}Visit0");
        let body = room
            .scripts
            .get(&id)
            .and_then(serde_json::Value::as_array)
            .with_context(|| format!("Fair visitor dialogue {id}"))?;
        ensure!(
            body.last() == Some(&json!({"command":"jumptextfaceplayer","args":[&text]}))
                && (body.len() == 1
                    || (body.len() == 3
                        && body[0]["command"] == "checkevent"
                        && body[1] == json!({"command":"iftrue","args":[&visit]}))),
            "Fair guest {id} must remain a resident, not an activity or trainer"
        );
        let has_visit = body.len() == 3;
        let index = room
            .objects
            .iter()
            .position(|actor| actor.script == id)
            .with_context(|| id.clone())?;
        let guest = &room.objects[index];
        ensure!(
            [guest.x, guest.y] == previous
                && guest.object_type == "OBJECTTYPE_SCRIPT"
                && guest.move_range_x == 0
                && guest.move_range_y == 0
                && guest.event_flag == "-1"
                && (guest.spritemovedata.starts_with("SPRITEMOVEDATA_STANDING_")
                    || guest.spritemovedata == "SPRITEMOVEDATA_SPINCLOCKWISE"),
            "Fair visitor moved or became a patrol: {id}"
        );
        ensure!(
            floor(data, room, next)
                && !reserved.contains(&next)
                && !patrol.contains(&next)
                && bodies.remove(&previous)
                && bodies.insert(next),
            "Invalid crowd position for {id} at {next:?}"
        );
        let guest = &mut room.objects[index];
        [guest.x, guest.y] = next;
        guest.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{direction}");
        super::text(room, &text, lines)?;
        if has_visit {
            super::text(room, &format!("{visit}Text"), return_lines(number))?;
        }
    }
    ensure!(
        bodies.len() == usize::from(u8::MAX),
        "Fair crowded actor capacity"
    );
    refresh_event_section(room);
    Ok(())
}
