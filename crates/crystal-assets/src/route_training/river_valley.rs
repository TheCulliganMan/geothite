//! The Minnesota Valley bends around a grove above Mankato. On the north
//! bank the trail climbs west of the shelf. The southbound ledge returns
//! directly to the footbridge. Both sections retain their original seams.
use anyhow::{Context, Result};
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::map::TilePosition;

use crate::{GameDataSet, MapModule};

const SOUTH: &str = "MnR03C00R01";
const NORTH: &str = "MnR03C00R00";

// Local walking coordinates of the northwest corner, then contiguous
// two-by-two blocks before and after. Leave modified roads alone.
type Strip = (u16, u16, &'static [u16], &'static [u16]);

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

fn offset(room: &MapModule, x: u16, y: u16) -> usize {
    usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2)
}

fn matches_road(room: &MapModule, strips: &[Strip]) -> bool {
    strips.iter().all(|&(x, y, old, new)| {
        let i = offset(room, x, y);
        old.len() == new.len() && room.blocks.get(i..i + old.len()) == Some(old)
    })
}

pub(super) fn install(data: &mut GameDataSet) -> Result<bool> {
    let sections = [
        (SOUTH, 21, 8, "mn_headwaters", MEADOW),
        (NORTH, 24, 24, "mn_outdoor_headwaters_stairs", BLUFF),
    ];
    if !sections.iter().all(|&(id, w, h, tileset, strips)| {
        data.maps.get(id).is_some_and(|room| {
            room.attributes.width == w
                && room.attributes.height == h
                && room.attributes.tileset_name == tileset
                && matches_road(room, strips)
        })
    }) {
        return Ok(false);
    }
    for (id, _, _, _, strips) in sections {
        let room = data.maps.get_mut(id).context("Minnesota Valley section")?;
        for &(x, y, _, blocks) in strips {
            let i = offset(room, x, y);
            room.blocks[i..i + blocks.len()].copy_from_slice(blocks);
        }
        let bytes = room
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let label = room
            .attributes
            .blocks_label
            .as_ref()
            .context("valley blocks")?;
        data.map_blocks
            .insert(label.clone(), crate::encode_base64_bytes(&bytes));
    }
    Ok(true)
}

pub(super) fn publish(data: &mut GameDataSet) -> Result<()> {
    for name in [SOUTH, NORTH] {
        let room = &data.maps[name];
        crate::insert_compiled_map_split_payloads(
            &mut data.map_scripts,
            &mut data.npcs,
            name,
            room.attributes
                .map_scripts_label
                .as_deref()
                .context("valley scripts")?,
            room.attributes
                .map_events_label
                .as_deref()
                .context("valley events")?,
            room,
        )?;
    }
    Ok(())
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
