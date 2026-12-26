//! One lake, not two unrelated water sprites: the Route 18 basin meets its
//! park bay on an actual reciprocal Surf seam, with the original shore path
//! and all pre-existing walkable land and object/event coordinates retained.
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use crystal_core::world::{
    collision::{permissions, sample_collision},
    map::TilePosition,
    session::connection_for_tile_checked,
};
use serde_json::json;

const EAST: &str = "MnR18C01R00";
const PARK: &str = "MnMilleLacs";
const W: usize = 24;
const H: u16 = 28;

impl GameDataSet {
    /// Materialize the shared bay in the basin release, preserving save
    /// coordinates and the existing map names, offsets, scripts and objects.
    pub fn materialize_mille_lacs_continuity(&mut self) -> Result<()> {
        let (Some(east), Some(park)) = (self.maps.get(EAST), self.maps.get(PARK)) else {
            return Ok(());
        };
        if (
            east.attributes.width,
            east.attributes.height,
            east.attributes.tileset_name.as_str(),
        ) != (8, 44, "mn_r18_shore")
            || (
                park.attributes.width,
                park.attributes.height,
                park.attributes.tileset_name.as_str(),
            ) != (24, 20, "mn_headwaters")
        {
            return Ok(());
        }
        let mut east = east.clone();
        let mut park = park.clone();
        // The original entrance through the north-shore path stays two tiles
        // wide. Sand joins sand across its last grassy block.
        replace(&mut east, 7, 5, 0x02, 0x01)?;
        // The phantom vertical buoy stripe was splitting a contiguous lake.
        // North of the opening, the woods on the park side are the bank.
        replace(&mut east, 7, 10, 0x32, 0x59)?;
        for y in 11..=23 {
            replace(&mut east, 7, y, 0x36, if y < 15 { 0x59 } else { 0x35 })?;
        }
        // The right park boundary is a real wooded bank instead of an
        // unexplained stripe of pebbles. Its forest still closes the map.
        for y in 6..=17 {
            replace(&mut park, 22, y, 0x36, 0x35)?;
        }
        for x in 11..=22 {
            replace(&mut park, x, 18, if x == 22 { 0x3a } else { 0x39 }, 0x35)?;
        }
        // Round the peninsula tip through six previously solid forest cells. No old walkable square disappears.
        for (x, y, old) in [
            (0, 16, 5),
            (0, 17, 5),
            (1, 17, 5),
            (0, 18, 5),
            (1, 18, 5),
            (2, 18, 5),
        ] {
            replace(&mut park, x, y, old, 0x35)?;
        }
        // Park is a north-shore peninsula surrounded by lake. New bay wraps
        // its existing picnic cove and roost, without moving any land tile,
        // and bends into a continuous wooded southern bank. In metatile rows
        // 16-24 the western edge connects to Route18's east edge (15-23).
        let bay: [&str; 9] = [
            "~~~nnnnnnnn~~~~~~~~~~~et",
            "~~~~~~~~~~~~~~~~~~~~~~et",
            "~~~~~~~~~~~~~~~~~~~~~~et",
            "~~~~~~~~~~~~~~~~~~~~~ett",
            "~~~~~~~~~~~~~~~~~~~~ettt",
            "~~~~~~~~~~~~~~~~~~ettttt",
            "tttw~~~~~~~~~~~~~etttttt",
            "ttttttw~~~~~~~~etttttttt",
            "tttttttttttttttttttttttt",
        ];
        ensure!(
            park.blocks[19 * W..].iter().all(|id| *id == 5),
            "Mille Lacs original southern wood boundary changed"
        );
        park.blocks.truncate(19 * W);
        for (r, row) in bay.iter().enumerate() {
            ensure!(row.len() == W, "Mille Lacs bay width");
            for (x, c) in row.bytes().enumerate() {
                park.blocks.push(match c {
                    b'n' => 0x76,
                    b'~' | b'w' | b'e' => 0x35,
                    // Real existing headwaters canopy metatiles, selectively
                    // broken up instead of placing a row of identical trees.
                    b't' => match (x + 3 * r) % 7 {
                        2 => 0xac,
                        5 => 0xae,
                        _ => 5,
                    },
                    _ => anyhow::bail!("Mille Lacs unknown bay cell"),
                });
            }
        }
        park.attributes.height = H;
        ensure!(
            park.blocks.len() == usize::from(H) * W,
            "Mille Lacs bay height"
        );
        // Guard all old collision-relevant playable positions (including saved
        // positions and all actor approaches) against accidental loss.
        for altered in [&east, &park] {
            let original = &self.maps[&altered.id];
            let tileset = &self.tilesets[&altered.attributes.tileset_name].collision;
            for (before, after) in original.blocks.iter().zip(&altered.blocks) {
                let original_cells = &tileset[&format!("{before:02x}")];
                let changed_cells = &tileset[&format!("{after:02x}")];
                for (old, new) in original_cells.iter().zip(changed_cells) {
                    ensure!(
                        old == new || (matches!(old.as_str(), "WALL" | "BUOY") && new == "WATER"),
                        "Mille Lacs would remove an existing playable location"
                    );
                }
            }
        }
        // Check exact native surface and reciprocal mapping instead of just
        // matching the bitmap outlines. Validate before publishing either map.
        for (left, right) in [(east.clone(), park.clone()), (park.clone(), east.clone())] {
            let from_east = left.id == EAST;
            let left_native = crystal_core::world::map::OverworldMapData::from_attributes(
                &left.id,
                &left.attributes,
                left.blocks.clone(),
            );
            let right_native = crystal_core::world::map::OverworldMapData::from_attributes(
                &right.id,
                &right.attributes,
                right.blocks.clone(),
            );
            let lc = self.tileset_collision(&left.attributes.tileset_name)?;
            let rc = self.tileset_collision(&right.attributes.tileset_name)?;
            for (y, wanted) in (10..=11)
                .map(|y| (y, permissions::FLOOR))
                .chain((30..=47).map(|y| (y, permissions::WATER)))
            {
                let (local_y, remote_y) = if from_east { (y, y + 2) } else { (y + 2, y) };
                let (edge_x, outside_x, remote_x) =
                    if from_east { (15, 16, 0) } else { (0, -1, 15) };
                let local = TilePosition::new(edge_x, local_y);
                let remote = TilePosition::new(remote_x, remote_y);
                ensure!(
                    sample_collision(&left_native, &lc, local)
                        .is_some_and(|v| v.permission == wanted)
                        && sample_collision(&right_native, &rc, remote)
                            .is_some_and(|v| v.permission == wanted),
                    "Mille Lacs reciprocal surface at {local:?}"
                );
                let transition = connection_for_tile_checked(
                    &left_native,
                    TilePosition::new(outside_x, local_y),
                )?
                .context("Mille Lacs reciprocal connection")?;
                // Project against the revised destination attributes before applying.
                // Every prior coordinate stays at the same origin.
                let target = crate::connection_destination_tile(
                    transition.tile,
                    &transition.connection.direction,
                    transition.connection.offset,
                    &right.attributes,
                )?;
                ensure!(
                    transition.connection.target_map == right.id && target == remote,
                    "Mille Lacs native seam projection"
                );
            }
        }
        self.publish_mille_lacs_bay(east)?;
        self.publish_mille_lacs_bay(park)
    }

    fn publish_mille_lacs_bay(&mut self, room: MapModule) -> Result<()> {
        let attr = &room.attributes;
        let constant = attr.map_constant.as_ref().context("Mille Lacs constant")?;
        let label = attr.blocks_label.as_ref().context("Mille Lacs blocks")?;
        let bytes = room
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        self.map_blocks
            .insert(label.clone(), crate::encode_base64_bytes(&bytes));
        self.map_attributes.insert(room.id.clone(), attr.clone());
        self.map_dimensions.insert(
            constant.clone(),
            json!({"width":attr.width,"height":attr.height}),
        );
        let meta = self
            .runtime_map_metadata
            .get_mut(constant)
            .context("Mille Lacs metadata")?;
        meta.width = attr.width;
        meta.height = attr.height;
        self.maps.insert(room.id.clone(), room);
        Ok(())
    }
}

fn replace(room: &mut MapModule, x: usize, y: usize, from: u16, to: u16) -> Result<()> {
    let index = y * usize::from(room.attributes.width) + x;
    ensure!(
        room.blocks.get(index) == Some(&from),
        "unexpected {} shoreline at {x},{y}",
        room.id
    );
    room.blocks[index] = to;
    Ok(())
}
