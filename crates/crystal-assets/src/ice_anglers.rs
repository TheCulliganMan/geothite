//! Frozen-lake visitors. These are ordinary optional trainers with stable
//! identities and independent victory flags, not seasonal save-state actors.
//! The world engine owns the MN_ICE_FISHER_ visibility/adjacent hole contract.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use anyhow::{Context, Result, ensure};
use crystal_core::map::ObjectEvent;
use crystal_core::models::{Trainer, TrainerPartyPokemon};
use crystal_core::northstar::winter_water as winter;
use crystal_core::world::map::TilePosition;
use crystal_core::world::object_capacity::MAX_MAP_OBJECTS;
use serde_json::{Value, json};

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::runtime_script_authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule};

struct Angler {
    map: &'static str,
    suffix: &'static str,
    name: &'static str,
    tile: [u16; 2],
    woman: bool,
    team: &'static [(&'static str, u8)],
    seen: &'static [&'static str],
    won: &'static [&'static str],
    lost: &'static [&'static str],
    after: &'static [&'static str],
}

const ANGLERS: &[Angler] = &[
    Angler {
        map: "MnMilleLacs",
        suffix: "MILLE_GUS",
        name: "GUS",
        tile: [29, 15],
        woman: false,
        team: &[("PIKEMAN", 33), ("KEYPOUT", 32)],
        seen: &[
            "No bites yet.",
            "Care for a match?",
            "A PIKEMAN took",
            "my lure yesterday.",
        ],
        won: &["Ha! You landed", "that one!"],
        lost: &["Never give up.", "Try another lure."],
        after: &["Try this hole.", "Use your ROD."],
    },
    Angler {
        map: "MnMilleLacs",
        suffix: "MILLE_BECK",
        name: "BECK",
        tile: [35, 23],
        woman: true,
        team: &[("CRAPPELLER", 34), ("RIMEFOIL", 36), ("TROLLURE", 35)],
        seen: &[
            "RIMEFOIL prefers",
            "these cold waters.",
            "Let's battle while",
            "the fish wait.",
        ],
        won: &["My line's quiet.", "What a loud match!"],
        lost: &["Good team!", "Keep it warm."],
        after: &["Want a RIMEFOIL?", "Try a SUPER ROD."],
    },
    Angler {
        map: "MnLeechLake",
        suffix: "LEECH_HOLT",
        name: "HOLT",
        tile: [34, 23],
        woman: false,
        team: &[("PIKELING", 33), ("JIGLET", 35), ("SCUTLET", 34)],
        seen: &[
            "JIGLET likes",
            "my bright lure.",
            "Want to see how",
            "it battles?",
        ],
        won: &["Good catch!", "You're tough!"],
        lost: &["That's one for me.", "Try again anytime."],
        after: &["I let the small", "ones swim free."],
    },
    Angler {
        map: "MnLeechLake",
        suffix: "LEECH_INEZ",
        name: "INEZ",
        tile: [50, 40],
        woman: true,
        team: &[("REEDRAFT", 35), ("CLINKLAW", 36), ("MUDNIP", 37)],
        seen: &[
            "I came from the",
            "island shelter.",
            "My team enjoys",
            "a winter outing.",
        ],
        won: &["You reeled me in!", "Nice match."],
        lost: &["Careful! My", "CLINKLAW grips!"],
        after: &["In spring I fish", "from the island."],
    },
    Angler {
        map: "MnLakeItasca",
        suffix: "ITASCA_NORA",
        name: "NORA",
        tile: [25, 16],
        woman: true,
        team: &[("TAPDUCK", 33), ("LEECHIMP", 34), ("REEDRAFT", 35)],
        seen: &[
            "These are the",
            "headwaters!",
            "TAPDUCK loves",
            "the shallows.",
        ],
        won: &["The best catch", "was a good match!"],
        lost: &["That's the spirit.", "Keep practicing."],
        after: &["I release fish", "at the headwaters."],
    },
    Angler {
        map: "MnBoundaryWaters",
        suffix: "BOUNDARY_SOREN",
        name: "SOREN",
        tile: [13, 18],
        woman: false,
        team: &[("PIKEMAN", 46), ("YODELOON", 45)],
        seen: &[
            "Hear that loon?",
            "YODELOON's awake.",
            "A match will make",
            "some noise too.",
        ],
        won: &["That echo carried", "across the lake."],
        lost: &["You're close!", "Train a bit more."],
        after: &["I keep the shore", "quiet after dark."],
    },
    Angler {
        map: "MnBoundaryWaters",
        suffix: "BOUNDARY_RUTH",
        name: "RUTH",
        tile: [17, 10],
        woman: true,
        team: &[("CLINKLAW", 45), ("RICELING", 46), ("MUDNIP", 47)],
        seen: &[
            "MUDNIP stays by",
            "my fishing hole.",
            "Fancy a match",
            "before we go?",
        ],
        won: &["Fine winter", "training, that!"],
        lost: &["Don't get down.", "Another day, then."],
        after: &["Pack up your gear", "when you leave."],
    },
    Angler {
        map: "MnDetroitLakes",
        suffix: "DETROIT_OWEN",
        name: "OWEN",
        tile: [11, 26],
        woman: false,
        team: &[("JIGLET", 33), ("TROLLURE", 35), ("CRAPPELLER", 36)],
        seen: &[
            "My favorite is",
            "a big CRAPPELLER.",
            "We battle to keep",
            "our hands warm.",
        ],
        won: &["What a catch!", "You beat me."],
        lost: &["My lucky jig", "worked again."],
        after: &["There's good bait", "near the dock."],
    },
    Angler {
        map: "MnBemidji",
        suffix: "BEMIDJI_IDA",
        name: "IDA",
        tile: [40, 40],
        woman: true,
        team: &[("PIKELING", 32), ("JIGLET", 34), ("SCUTLET", 36)],
        seen: &[
            "The ice is thick.",
            "Watch the holes.",
            "A match will",
            "warm us up.",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["The middle holes", "are worth a try."],
    },
    Angler {
        map: "MnBoundaryWaters",
        suffix: "BOUNDARYWATERS_HANK",
        name: "HANK",
        tile: [7, 12],
        woman: false,
        team: &[("YODELOON", 43), ("PIKELING", 45)],
        seen: &[
            "I hauled my shack",
            "out at sunrise.",
            "Want a battle",
            "while we wait?",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Use a ROD at the", "blue opening."],
    },
    Angler {
        map: "MnBrainerd",
        suffix: "BRAINERD_MARA",
        name: "MARA",
        tile: [51, 10],
        woman: true,
        team: &[("PIKELING", 28), ("JIGLET", 30)],
        seen: &[
            "A quiet bite!",
            "Not a bad lake.",
            "Let's see your",
            "trail partner.",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["The shack keeps", "my gear dry."],
    },
    Angler {
        map: "MnDetroitLakes",
        suffix: "DETROITLAKES_NILS",
        name: "NILS",
        tile: [3, 31],
        woman: false,
        team: &[("JIGLET", 32), ("SCUTLET", 34), ("TROLLURE", 36)],
        seen: &[
            "The fish are slow",
            "under this ice.",
            "Fancy a match",
            "to pass the time?",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Don't block the", "open fishing hole."],
    },
    Angler {
        map: "MnLakeItasca",
        suffix: "LAKEITASCA_JUNE",
        name: "JUNE",
        tile: [36, 14],
        woman: true,
        team: &[("REEDRAFT", 32), ("LEECHIMP", 34)],
        seen: &[
            "I drill a small",
            "hole, not a road.",
            "Battle me before",
            "the line tugs!",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Cold water holds", "some fine catches."],
    },
    Angler {
        map: "MnLeechLake",
        suffix: "LEECHLAKE_FINN",
        name: "FINN",
        tile: [46, 16],
        woman: false,
        team: &[("PIKELING", 32), ("JIGLET", 34)],
        seen: &[
            "The ice is thick.",
            "Watch the holes.",
            "A match will",
            "warm us up.",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["The middle holes", "are worth a try."],
    },
    Angler {
        map: "MnMilleLacs",
        suffix: "MILLELACS_ADA",
        name: "ADA",
        tile: [27, 31],
        woman: true,
        team: &[("PIKEMAN", 31), ("TROLLURE", 33), ("BARBELISK", 36)],
        seen: &[
            "I hauled my shack",
            "out at sunrise.",
            "Want a battle",
            "while we wait?",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Use a ROD at the", "blue opening."],
    },
    Angler {
        map: "MnR06C00R00",
        suffix: "R06C00R00_OSCAR",
        name: "OSCAR",
        tile: [8, 37],
        woman: false,
        team: &[("PIKELING", 27), ("JIGLET", 29)],
        seen: &[
            "A quiet bite!",
            "Not a bad lake.",
            "Let's see your",
            "trail partner.",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["The shack keeps", "my gear dry."],
    },
    Angler {
        map: "MnR06C00R01",
        suffix: "R06C00R01_BEA",
        name: "BEA",
        tile: [32, 4],
        woman: true,
        team: &[("JIGLET", 27), ("SCUTLET", 29)],
        seen: &[
            "The fish are slow",
            "under this ice.",
            "Fancy a match",
            "to pass the time?",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Don't block the", "open fishing hole."],
    },
    Angler {
        map: "MnR07C00R00",
        suffix: "R07C00R00_LEIF",
        name: "LEIF",
        tile: [35, 26],
        woman: false,
        team: &[("LOOBIT", 31), ("PIKELING", 33), ("RAKEHORN", 36)],
        seen: &[
            "I drill a small",
            "hole, not a road.",
            "Battle me before",
            "the line tugs!",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Cold water holds", "some fine catches."],
    },
    Angler {
        map: "MnR07C00R01",
        suffix: "R07C00R01_ROSE",
        name: "ROSE",
        tile: [39, 31],
        woman: true,
        team: &[("PIKELING", 31), ("HATCHRUSH", 33)],
        seen: &[
            "The ice is thick.",
            "Watch the holes.",
            "A match will",
            "warm us up.",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["The middle holes", "are worth a try."],
    },
    Angler {
        map: "MnR08C00R00",
        suffix: "R08C00R00_ALEX",
        name: "ALEX",
        tile: [19, 22],
        woman: false,
        team: &[("LEECHURGE", 33), ("HISSIP", 35)],
        seen: &[
            "I hauled my shack",
            "out at sunrise.",
            "Want a battle",
            "while we wait?",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Use a ROD at the", "blue opening."],
    },
    Angler {
        map: "MnR08C00R01",
        suffix: "R08C00R01_MIRA",
        name: "MIRA",
        tile: [44, 20],
        woman: true,
        team: &[("HISSIP", 33), ("CROSSPOUT", 35), ("BANKMAW", 37)],
        seen: &[
            "A quiet bite!",
            "Not a bad lake.",
            "Let's see your",
            "trail partner.",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["The shack keeps", "my gear dry."],
    },
    Angler {
        map: "MnR09C00R00",
        suffix: "R09C00R00_LARS",
        name: "LARS",
        tile: [56, 31],
        woman: false,
        team: &[("YODELOON", 36), ("PIKELING", 38)],
        seen: &[
            "The fish are slow",
            "under this ice.",
            "Fancy a match",
            "to pass the time?",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Don't block the", "open fishing hole."],
    },
    Angler {
        // Relocate the same seasonal trainer to the first inland kettle
        // pond above Superior. Keep the original ID, flag and list position
        // so previously saved victory/rematch identity is not reallocated.
        map: "MnR11C00R01",
        suffix: "R10C01R00_FAY",
        name: "FAY",
        tile: [7, 18],
        woman: true,
        team: &[("SCUTLET", 38), ("BARBELISK", 40)],
        seen: &[
            "I drill a small",
            "hole, not a road.",
            "Battle me before",
            "the line tugs!",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Cold water holds", "some fine catches."],
    },
    Angler {
        map: "MnR12C00R00",
        suffix: "R12C00R00_OTTO",
        name: "OTTO",
        tile: [30, 26],
        woman: false,
        team: &[("YODELOON", 43), ("PIKELING", 45), ("PIKEMAN", 47)],
        seen: &[
            "The ice is thick.",
            "Watch the holes.",
            "A match will",
            "warm us up.",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["The middle holes", "are worth a try."],
    },
    Angler {
        map: "MnR13C00R00",
        suffix: "R13C00R00_NELL",
        name: "NELL",
        tile: [10, 15],
        woman: true,
        team: &[("YODELOON", 45), ("PIKELING", 47)],
        seen: &[
            "I hauled my shack",
            "out at sunrise.",
            "Want a battle",
            "while we wait?",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Use a ROD at the", "blue opening."],
    },
    Angler {
        map: "MnR13C00R01",
        suffix: "R13C00R01_ERIK",
        name: "ERIK",
        tile: [51, 16],
        woman: false,
        team: &[("PIKELING", 45), ("PIKEMAN", 47)],
        seen: &[
            "A quiet bite!",
            "Not a bad lake.",
            "Let's see your",
            "trail partner.",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["The shack keeps", "my gear dry."],
    },
    Angler {
        map: "MnR15C00R00",
        suffix: "R15C00R00_SAGE",
        name: "SAGE",
        tile: [32, 8],
        woman: true,
        team: &[("MUDNIP", 31), ("RONDIVE", 33), ("POTHOLLOW", 36)],
        seen: &[
            "The fish are slow",
            "under this ice.",
            "Fancy a match",
            "to pass the time?",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Don't block the", "open fishing hole."],
    },
    Angler {
        map: "MnR18C00R00",
        suffix: "R18C00R00_RENE",
        name: "RENE",
        tile: [37, 39],
        woman: false,
        team: &[("PIKELING", 31), ("SCUTLET", 33)],
        seen: &[
            "I drill a small",
            "hole, not a road.",
            "Battle me before",
            "the line tugs!",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Cold water holds", "some fine catches."],
    },
    Angler {
        map: "MnR18C00R00",
        suffix: "R18C00R00_ELLEN",
        name: "ELLEN",
        tile: [44, 47],
        woman: true,
        team: &[("PIKELING", 31), ("SCUTLET", 33)],
        seen: &[
            "The ice is thick.",
            "Watch the holes.",
            "A match will",
            "warm us up.",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["The middle holes", "are worth a try."],
    },
    Angler {
        map: "MnR18C00R00",
        suffix: "R18C00R00_KAI",
        name: "KAI",
        tile: [18, 51],
        woman: false,
        team: &[("PIKELING", 31), ("SCUTLET", 33), ("PIKEMAN", 36)],
        seen: &[
            "I hauled my shack",
            "out at sunrise.",
            "Want a battle",
            "while we wait?",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Use a ROD at the", "blue opening."],
    },
    Angler {
        map: "MnR18C01R00",
        suffix: "R18C01R00_INGA",
        name: "INGA",
        tile: [6, 47],
        woman: true,
        team: &[("TROLLURE", 31), ("JIGLET", 33)],
        seen: &[
            "A quiet bite!",
            "Not a bad lake.",
            "Let's see your",
            "trail partner.",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["The shack keeps", "my gear dry."],
    },
    Angler {
        map: "MnR20C00R00",
        suffix: "R20C00R00_TOVE",
        name: "TOVE",
        tile: [9, 17],
        woman: false,
        team: &[("YODELOON", 44), ("PIKELING", 46)],
        seen: &[
            "The fish are slow",
            "under this ice.",
            "Fancy a match",
            "to pass the time?",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Don't block the", "open fishing hole."],
    },
    Angler {
        map: "MnR20C01R00",
        suffix: "R20C01R00_MILO",
        name: "MILO",
        tile: [42, 12],
        woman: true,
        team: &[("PIKEMAN", 44), ("KEYPOUT", 46), ("SCUTLET", 49)],
        seen: &[
            "I drill a small",
            "hole, not a road.",
            "Battle me before",
            "the line tugs!",
        ],
        won: &["That was warm!", "Great match."],
        lost: &["Keep trying.", "The lake can wait."],
        after: &["Cold water holds", "some fine catches."],
    },
    Angler {
        map: "MnGrandRapids",
        suffix: "GRANDRAPIDS_VERA",
        name: "VERA",
        tile: [35,39],
        woman: true,
        team: &[("YODELOON",36),("PIKEMAN",38)],
        seen: &["The old mill pond", "has frozen solid.", "PIKEMAN came up", "through this hole!"],
        won: &["What a catch!", "The ice is quiet."],
        lost: &["There's time for", "another cast."],
        after: &["The west shack is", "good for shelter.", "Fish a center hole", "with your ROD."],
    },
    Angler {
        map: "MnR11C00R01",
        suffix: "R11_BASALT_IVAR",
        name: "IVAR",
        tile: [10,36],
        woman: false,
        team: &[("TORROUT",39),("BARBELISK",43)],
        seen: &["Up above the lake,", "this pond freezes.", "TORROUT still bite", "under the ice!"],
        won: &["A lively catch!", "Well played."],
        lost: &["Keep your gloves", "on in this cold!"],
        after: &["Fish this pond.", "Superior is open."],
    },
    Angler {
        map: "MnR11C00R02",
        suffix: "R11_SPLIT_SAGE",
        name: "SAGE",
        tile: [10,12],
        woman: true,
        team: &[("RILLBOW",39),("SCUTLET",41)],
        seen: &["The woods shelter", "this little pond.", "I brought SCUTLET", "for a snow battle."],
        won: &["That warmed me up!"],
        lost: &["The fish can wait.", "Try again."],
        after: &["Use your ROD in", "the little hole."],
    },
];

fn identity(row: &Angler) -> String {
    format!("MN_ICE_FISHER_{}", row.suffix)
}
fn class(row: &Angler) -> &'static str {
    if row.woman {
        "MN_VAR_ICE_ANGLER_F"
    } else {
        "MN_VAR_ICE_ANGLER"
    }
}

fn cell<'a>(data: &'a GameDataSet, room: &MapModule, [x, y]: [u16; 2]) -> Option<&'a str> {
    if x / 2 >= room.attributes.width || y / 2 >= room.attributes.height {
        return None;
    }
    let block = room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))?;
    data.tilesets
        .get(&room.attributes.tileset_name)?
        .collision
        .get(&format!("{block:02x}"))?
        .get(usize::from(y % 2 * 2 + x % 2))
        .map(String::as_str)
}

fn adjacent([x, y]: [u16; 2]) -> impl Iterator<Item = [u16; 2]> {
    [
        x.checked_sub(1).map(|x| [x, y]),
        x.checked_add(1).map(|x| [x, y]),
        y.checked_sub(1).map(|y| [x, y]),
        y.checked_add(1).map(|y| [x, y]),
    ]
    .into_iter()
    .flatten()
}

// A thawed water tile must not be an authored door, actor, sign or story
// trigger. In frozen conditions there must be a walkable route from a
// neighboring square to native shore, avoiding every actor and explicit hole.
fn placement(data: &GameDataSet, room: &MapModule, row: &Angler) -> Result<()> {
    let at = row.tile;
    let hole = [at[0] + 1, at[1]];
    let occupied: BTreeSet<_> = room
        .objects
        .iter()
        .map(|o| [o.x, o.y])
        .chain(room.events.warps.iter().map(|w| [w.x, w.y]))
        .chain(room.events.coord_events.iter().map(|w| [w.x, w.y]))
        .chain(room.events.bg_events.iter().map(|w| [w.x, w.y]))
        .chain(
            ANGLERS
                .iter()
                .filter(|a| a.map == row.map && a.suffix != row.suffix)
                .flat_map(|a| [a.tile, [a.tile[0] + 1, a.tile[1]]]),
        )
        .collect();
    ensure!(
        room.objects.len() < MAX_MAP_OBJECTS
            && !occupied.contains(&at)
            && !occupied.contains(&hole)
            && cell(data, room, at) == Some("WATER")
            && cell(data, room, hole) == Some("WATER")
            && winter::ice_hole(
                row.map,
                TilePosition::new(hole[0] as i16, hole[1] as i16),
                room.attributes.width * 2,
                room.attributes.height * 2
            )
            && winter::ice_shack_origin(row.map, TilePosition::new(at[0] as i16, at[1] as i16))
                .is_none(),
        "Invalid frozen angler/hole {:?}/{hole:?} on {}",
        at,
        row.map
    );
    let width = room.attributes.width * 2;
    let height = room.attributes.height * 2;
    let passable = |tile: [u16; 2]| {
        let pos = TilePosition::new(tile[0] as i16, tile[1] as i16);
        !occupied.contains(&tile)
            && winter::ice_shack_origin(row.map, pos).is_none()
            && !winter::ice_hole(row.map, pos, width, height)
            && tile != at
            && tile != hole
            && (!matches!(cell(data, room, tile), Some("WATER" | "ICE" | "ICE_2B"))
                || winter::seasonal_basin(row.map, pos))
            && matches!(
                cell(data, room, tile),
                Some("WATER" | "ICE" | "ICE_2B" | "FLOOR" | "TALL_GRASS" | "BRIDGE_NS_DECK")
            )
    };
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    for y in 0..height {
        for x in 0..width {
            let tile = [x, y];
            if (x == 0 || x + 1 == width || y == 0 || y + 1 == height)
                && cell(data, room, tile) == Some("FLOOR")
                && passable(tile)
                && visited.insert(tile)
            {
                queue.push_back(tile);
            }
        }
    }
    while let Some(tile) = queue.pop_front() {
        for neighbor in adjacent(tile) {
            if passable(neighbor) && visited.insert(neighbor) {
                queue.push_back(neighbor);
            }
        }
    }
    ensure!(
        adjacent(at).any(|p| visited.contains(&p)) && adjacent(hole).any(|p| visited.contains(&p)),
        "Frozen angler at {at:?} has no shore approaches in {}",
        row.map
    );
    Ok(())
}

fn build_trainer(data: &GameDataSet, template: &Trainer, row: &Angler) -> Result<Trainer> {
    let mut trainer = template.clone();
    trainer.trainer_id = identity(row);
    trainer.trainer_class = class(row).into();
    trainer.name = row.name.into();
    trainer.win_quote.clear();
    trainer.lose_quote.clear();
    trainer.items.clear();
    let dvs = template.party.first().context("fisher template DVs")?.dvs;
    trainer.party = row
        .team
        .iter()
        .map(|&(species, level)| {
            let partner = data.create_pokemon(species, level, dvs)?;
            Ok(TrainerPartyPokemon {
                species: species.into(),
                level,
                moves: partner.moves,
                item: None,
                dvs,
            })
        })
        .collect::<Result<_>>()?;
    Ok(trainer)
}

fn text(lines: &[&str]) -> Result<Value> {
    let pages: Vec<_> = lines
        .chunks(2)
        .map(|lines| AuthoredDialoguePage {
            lines: lines.iter().map(|line| (*line).into()).collect(),
        })
        .collect();
    compile(&pages)
}

fn scripts(row: &Angler, flag: &str) -> Result<BTreeMap<String, Value>> {
    let id = identity(row);
    let seen = format!("{id}Seen");
    let won = format!("{id}Won");
    let lost = format!("{id}Lost");
    let after = format!("{id}After");
    let revisit = format!("{id}ReturnText");
    Ok(BTreeMap::from([
        (
            id.clone(),
            json!([c(
                "trainer",
                &[class(row), &id, flag, &seen, &won, &lost, &after]
            )]),
        ),
        (
            after,
            json!([
                c("endifjustbattled", &[]),
                c("jumptextfaceplayer", &[&revisit])
            ]),
        ),
        (seen, text(row.seen)?),
        (won, text(row.won)?),
        (lost, text(row.lost)?),
        (revisit, text(row.after)?),
    ]))
}

fn publish(data: &mut GameDataSet, room: &mut MapModule, row: &Angler, flag: &str) -> Result<()> {
    placement(data, room, row)?;
    let id = identity(row);
    let rows = scripts(row, flag)?;
    ensure!(
        rows.keys()
            .all(|k| !room.scripts.contains_key(k) && !data.map_scripts.contains_key(k)),
        "duplicate ice angler scripts"
    );
    room.trainer_scripts
        .extend(crate::parse_trainer_scripts(&room.id, &rows)?);
    room.script_object_commands
        .extend(crate::parse_script_object_commands(&room.id, &rows)?);
    room.script_text_commands
        .extend(crate::parse_script_text_commands(&room.id, &rows)?);
    room.script_text_bodies
        .extend(crate::parse_script_text_bodies(&room.id, &rows)?);
    room.script_runtime_commands
        .extend(crate::parse_script_runtime_commands(&room.id, &rows)?);
    room.script_control_commands
        .extend(crate::parse_script_control_commands(&room.id, &rows)?);
    room.scripts.extend(rows);
    room.objects.push(ObjectEvent {
        sprite: format!("SPRITE_{}", class(row)),
        sprite_has_facings: true,
        x: row.tile[0],
        y: row.tile[1],
        spritemovedata: "SPRITEMOVEDATA_STANDING_RIGHT".into(),
        move_range_x: 0,
        move_range_y: 0,
        hram_x: -1,
        hram_y: -1,
        pal: 0,
        object_type: "OBJECTTYPE_TRAINER".into(),
        radius: 0, // Fishing is optional; discovery requires a conversation.
        script: id.clone(),
        label: None,
        event_flag: "-1".into(),
        object_identifier: Some(id),
        sightline_direction_override: Some("RIGHT".into()),
    });
    refresh_event_section(room);
    let attrs = &room.attributes;
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &room.id,
        attrs.map_scripts_label.as_deref().context("lake scripts")?,
        attrs.map_events_label.as_deref().context("lake events")?,
        room,
    )?;
    Ok(())
}

impl GameDataSet {
    /// Append frozen-lake trainers after other runtime authoring allocations,
    /// before the trainer wardrobe publishes the two native class art banks.
    /// Existing actor slots, maps, weather logic and save flag indices remain
    /// unchanged. Seasonal visibility is handled by the world engine.
    ///
    /// # Errors
    /// Rejects occupied actor/hole positions, invalid teams or duplicate IDs.
    pub fn materialize_ice_anglers(&mut self) -> Result<()> {
        let template = self
            .trainers
            .trainers
            .values()
            .find(|t| t.trainer_class == "FISHER" && !t.party.is_empty())
            .context("native FISHER class")?
            .clone();
        let mut next_event = self
            .story_event_script_constants
            .global
            .iter()
            .chain(self.story_event_script_constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .map(|(_, &v)| v)
            .max()
            .context("native event namespace")?;
        let mut class_indices = BTreeMap::<&str, i64>::new();
        for row in ANGLERS {
            let id = identity(row);
            let flag = format!("EVENT_{id}_DEFEATED");
            ensure!(
                self.trainers.get(&id).is_none()
                    && !self.story_event_script_constants.global.contains_key(&id)
                    && !self.saved_story_event_constant_declares_flag(&flag),
                "duplicate ice angler {id}"
            );
            let mut room = self
                .maps
                .get(row.map)
                .with_context(|| format!("lake {}", row.map))?
                .clone();
            let trainer = build_trainer(self, &template, row)?;
            next_event = next_event
                .checked_add(1)
                .context("ice angler event capacity")?;
            ensure!(
                u16::try_from(next_event).is_ok(),
                "ice angler event capacity"
            );
            let number = class_indices.entry(class(row)).or_insert(0);
            *number += 1;
            publish(self, &mut room, row, &flag)?;
            self.maps.insert(row.map.into(), room);
            self.trainers.insert(trainer)?;
            self.story_event_script_constants
                .global
                .insert(flag, next_event);
            self.story_event_script_constants.global.insert(id, *number);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_winter_angler_dialogue_compiles_native_pages() -> Result<()> {
        for row in ANGLERS {
            for (kind, lines) in [
                ("seen", row.seen), ("won", row.won),
                ("lost", row.lost), ("return", row.after),
            ] {
                text(lines).with_context(|| format!("winter angler {}/{kind}", row.suffix))?;
            }
            // Exercise the same complete script assembly used by runtime
            // materialization, including the actual revisit text label.
            let rows = scripts(row, &format!("EVENT_{}_WON", identity(row)))
                .with_context(|| format!("winter angler script {}", row.suffix))?;
            assert_eq!(rows.len(), 6, "{} script set", row.suffix);
            assert!(rows.contains_key(&format!("{}ReturnText", identity(row))));
        }
        Ok(())
    }
}
