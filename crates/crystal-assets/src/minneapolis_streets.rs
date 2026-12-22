//! Open the river walks and service alleys in the compact mill city.

use anyhow::Result;

use crate::GameDataSet;

// Northwest walking square of each 2×2 pine block. All existing streets,
// including the cyclists' loops and the bridge decks, stay in place.
const OPENINGS: &[(u16, u16)] = &[
    // Carry the north trail straight through the garden and mill courts.
    (40, 18),
    (40, 20),
    (40, 40),
    (40, 42),
    // Join the river trail to the department store's west sidewalk.
    (44, 22),
    (46, 22),
    // From Jo's block, turn south beside the greenhouse to the lower bridge.
    (26, 44),
    (28, 44),
    (28, 46),
    (28, 48),
    (28, 50),
    (28, 52),
    // Pass east of the foreman's house from the market to the Route 4 road.
    // A short branch serves the back of the house below the boulevard pines.
    (62, 38),
    (62, 40),
    (62, 42),
    (60, 40),
    (58, 40),
];

impl GameDataSet {
    /// Replace only the unoccupied pine strips in the original street plan.
    /// Leave a custom layout or collision table intact.
    ///
    /// # Errors
    /// Returns an error if a block cannot be encoded in the split map data.
    pub(super) fn materialize_minneapolis_streets(&mut self) -> Result<()> {
        use anyhow::Context;

        let Some(city) = self.maps.get_mut("MnMinneapolis") else {
            return Ok(());
        };
        if city.attributes.tileset_name != "mn_minneapolis_city"
            || (city.attributes.width, city.attributes.height) != (40, 32)
            || city.blocks.len() != 40 * 32
        {
            return Ok(());
        }
        let Some(tiles) = self.tilesets.get(&city.attributes.tileset_name) else {
            return Ok(());
        };
        let collision = &tiles.collision;
        let (Some(pine), Some(walk)) = (collision.get("05"), collision.get("01")) else {
            return Ok(());
        };
        if pine.as_slice() != ["WALL"; 4] || walk.as_slice() != ["FLOOR"; 4] {
            return Ok(());
        }

        let index = |x: u16, y: u16| usize::from(y / 2) * 40 + usize::from(x / 2);
        let opens = |x: u16, y: u16| OPENINGS.contains(&(x & !1, y & !1));
        if OPENINGS
            .iter()
            .any(|&(x, y)| city.blocks[index(x, y)] != 0x05)
            || city.events.warps.iter().any(|w| opens(w.x, w.y))
            || city.events.bg_events.iter().any(|e| opens(e.x, e.y))
            || city.events.coord_events.iter().any(|e| opens(e.x, e.y))
            || city.objects.iter().any(|o| opens(o.x, o.y))
            || city.script_block_changes.iter().any(|c| opens(c.x, c.y))
        {
            return Ok(());
        }

        // Publish the split block payload and the assembled map together.
        if let Some(label) = &city.attributes.blocks_label {
            let mut bytes = city
                .blocks
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<Result<Vec<_>, _>>()
                .context("encode Minneapolis street blocks")?;
            for &(x, y) in OPENINGS {
                bytes[index(x, y)] = 0x01;
            }
            self.map_blocks
                .insert(label.clone(), crate::encode_base64_bytes(&bytes));
        }
        for &(x, y) in OPENINGS {
            city.blocks[index(x, y)] = 0x01;
        }
        Ok(())
    }
}
