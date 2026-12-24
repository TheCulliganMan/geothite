//! Keep native map blocks, script tables and event rows aligned with the
//! applied trail. Only change a road if both sections match the source.
use anyhow::{Context, Result};

use crate::{GameDataSet, MapModule};

// Local walking coordinates of the northwest corner, then contiguous
// two-by-two blocks before and after. Leave modified roads alone.
pub(super) type Strip = (u16, u16, &'static [u16], &'static [u16]);

fn offset(room: &MapModule, x: u16, y: u16) -> usize {
    usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2)
}

fn matches_road(room: &MapModule, strips: &[Strip]) -> bool {
    strips.iter().all(|&(x, y, old, new)| {
        let i = offset(room, x, y);
        old.len() == new.len() && room.blocks.get(i..i + old.len()) == Some(old)
    })
}

type Section<'a> = (&'a str, u16, u16, &'a str, &'a [Strip]);

pub(super) fn install(data: &mut GameDataSet, sections: &[Section<'_>]) -> Result<bool> {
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
    for &(id, _, _, _, strips) in sections {
        let room = data.maps.get_mut(id).context("road section")?;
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
            .context("road blocks")?;
        data.map_blocks
            .insert(label.clone(), crate::encode_base64_bytes(&bytes));
    }
    Ok(true)
}

pub(super) fn publish(data: &mut GameDataSet, sections: [&str; 2]) -> Result<()> {
    for name in sections {
        let room = &data.maps[name];
        crate::insert_compiled_map_split_payloads(
            &mut data.map_scripts,
            &mut data.npcs,
            name,
            room.attributes
                .map_scripts_label
                .as_deref()
                .context("road scripts")?,
            room.attributes
                .map_events_label
                .as_deref()
                .context("road events")?,
            room,
        )?;
    }
    Ok(())
}
