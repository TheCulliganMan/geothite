//! The Minnesota Valley bends around a grove above Mankato. On the north
//! bank the trail climbs west of the shelf. The southbound ledge returns
//! directly to the footbridge. Both sections retain their original seams.
use anyhow::Result;
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::map::TilePosition;

use super::terrain::{self, Strip};
use crate::GameDataSet;

const SOUTH: &str = "MnR03C00R01";
const NORTH: &str = "MnR03C00R00";

const MEADOW: &[Strip] = &[
    (4, 4, &[0xc3, 0x02, 0x02], &[0xc9, 0xbf, 0xbd]),
    (22, 4, &[0xbf], &[0xc3]),
    (36, 4, &[0x02, 0xc0], &[0xc6, 0x03]),
    (2, 6, &[0xbd, 0xbd], &[0xc3, 0xc9]),
    (
        14,
        6,
        &[0xc9, 0xc3, 0x02, 0x02, 0x02, 0xc0],
        &[0xc7, 0xc6, 0xc7, 0xc0, 0xbf, 0xc6],
    ),
    (36, 6, &[0xbd, 0xc7, 0xbd], &[0xc7, 0xc6, 0x04]),
    (8, 8, &[0xbd, 0xbf], &[0x04, 0x03]),
    (
        14,
        8,
        &[0xbf, 0x03, 0xc9, 0xbd, 0xbd, 0xc6],
        &[0xbe, 0xba, 0xbb, 0xc4, 0x03, 0xbd],
    ),
    (38, 8, &[0x02, 0x02], &[0xbd, 0xc3]),
    (4, 10, &[0xc6, 0x02, 0x02], &[0xbd, 0xc3, 0xbf]),
    (
        12,
        10,
        &[0xc3, 0x02, 0x02, 0xbd, 0x04, 0x04, 0x02],
        &[0xc7, 0xc6, 0xc1, 0xac, 0xbb, 0xbe, 0xbc],
    ),
    (
        8,
        12,
        &[0xbd, 0xbd, 0xc6, 0x02, 0x02, 0xc0],
        &[0xc0, 0xc3, 0xbd, 0xc6, 0xc7, 0xc6],
    ),
];

const BLUFF: &[Strip] = &[
    (8, 6, &[0x02, 0x02], &[0xec, 0xe8]),
    (6, 8, &[0xf1, 0x02, 0x02], &[0xe9, 0xe6, 0xe7]),
    (16, 8, &[0xf1, 0xf1, 0xed], &[0xed, 0xf3, 0xeb]),
    (
        2,
        10,
        &[
            0x02, 0x02, 0x03, 0x04, 0x02, 0x02, 0x02, 0x03, 0xf1, 0xed, 0x02, 0x02,
        ],
        &[
            0xf5, 0xf3, 0xf3, 0xeb, 0xf3, 0xe9, 0xf2, 0xeb, 0x02, 0xf5, 0xed, 0xf1,
        ],
    ),
    (4, 12, &[0xeb], &[0xf3]),
    (8, 12, &[0x04, 0x02], &[0xf5, 0xed]),
    (14, 12, &[0x02, 0x02, 0x02], &[0xe7, 0xc4, 0xf3]),
    (2, 14, &[0x04, 0x01], &[0xf5, 0xeb]),
    (10, 14, &[0xeb, 0xeb], &[0xed, 0xe9]),
    (16, 14, &[0x02, 0xf3], &[0xc6, 0xef]),
    (24, 14, &[0x02, 0x02], &[0xed, 0x03]),
    (4, 16, &[0xe6], &[0x02]),
    (12, 16, &[0x02], &[0xc4]),
    (20, 16, &[0x04], &[0xeb]),
    (2, 18, &[0x03], &[0xeb]),
    (4, 20, &[0x02, 0x02], &[0xeb, 0xf3]),
    (16, 20, &[0xed], &[0x57]),
    (6, 22, &[0xf2, 0x02, 0x04], &[0xf3, 0xeb, 0xf1]),
    (14, 22, &[0xf3, 0xf1], &[0xe9, 0xf3]),
    (4, 24, &[0x04, 0x02], &[0xed, 0x03]),
    (28, 30, &[0xed, 0xf1], &[0xf3, 0xeb]),
    (28, 32, &[0xed, 0xf1, 0x02], &[0xe9, 0xf3, 0xed]),
    (12, 34, &[0xf5], &[0xeb]),
    (26, 34, &[0x03, 0xf1, 0xf5, 0xf5], &[0xf5, 0xf3, 0xeb, 0x03]),
    (26, 36, &[0x03, 0x03, 0xf1], &[0xf1, 0xf5, 0xed]),
    (2, 38, &[0x02, 0xe9], &[0xf1, 0xed]),
    (30, 38, &[0xf5, 0xed], &[0x03, 0xf3]),
    (4, 40, &[0xe9, 0xf1, 0xf5, 0xed], &[0xed, 0xf5, 0xe9, 0xeb]),
    (30, 40, &[0xe9, 0x02], &[0xeb, 0xf3]),
    (4, 42, &[0xf3, 0xeb], &[0xf5, 0xed]),
    (10, 42, &[0xeb, 0xf3], &[0xf1, 0x03]),
    (28, 42, &[0x02, 0xf3, 0xeb, 0x04], &[0xed, 0x03, 0xe9, 0xf3]),
    (10, 44, &[0x04, 0x02], &[0xf1, 0xf5]),
    (32, 44, &[0x02, 0x02, 0x02], &[0xf5, 0xeb, 0xf3]),
];

pub(super) fn install(data: &mut GameDataSet) -> Result<bool> {
    terrain::install(
        data,
        &[
            (SOUTH, 21, 8, "mn_headwaters", MEADOW),
            (NORTH, 24, 24, "mn_outdoor_headwaters_stairs", BLUFF),
        ],
    )
}

pub(super) fn publish(data: &mut GameDataSet) -> Result<()> {
    terrain::publish(data, [SOUTH, NORTH])
}

pub(crate) fn new_post(map: &str, id: &str) -> bool {
    matches!(
        (map, id),
        (SOUTH, "MN_R03_T06" | "MN_R03_T07" | "MN_R03_T08")
            | (
                NORTH,
                "MN_R03_T09" | "MN_R03_T10" | "MN_R03_T11" | "MN_R03_T12"
            )
    )
}

impl GameDataSet {
    /// Move an old checkpoint off a newly planted block or ledge. Keep the
    /// same entrance side of each bend and leave existing legal tiles alone.
    pub fn restore_river_valley_landing(&self, state: &mut GameState) {
        let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld else {
            return;
        };
        let (map, x, y) = (map_name.as_str(), tile.x, tile.y);
        let landing = match (map, x, y) {
            (SOUTH, 14..=21, 8..=9) => (x, 7),
            // The southbound sign occupies (20, 12).
            (SOUTH, 20, 10..=11) => (19, 12),
            (SOUTH, 16..=23, 10..=11) => (x, 12),
            (SOUTH, 24..=25, 10..=11) => (x, 9),
            (NORTH, 8..=11, 6..=9) => (x, 10),
            (NORTH, 14..=17, 12..=13) => (x, 11),
            (NORTH, 16..=19, 14..=15) => (x, 16),
            (NORTH, 12..=13, 16..=17) => (11, y),
            (NORTH, 16..=17, 20..=21) => (x, 22),
            _ => return,
        };
        let Some(room) = self.maps.get(map) else {
            return;
        };
        if room.objects.iter().any(|o| new_post(map, &o.script))
            && !super::footing(self, room, [x as u16, y as u16])
            && super::footing(self, room, [landing.0 as u16, landing.1 as u16])
        {
            *tile = TilePosition::new(landing.0, landing.1);
        }
    }
}
