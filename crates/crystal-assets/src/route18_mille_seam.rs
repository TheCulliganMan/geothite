//! Exactly two reciprocal dry lanes enter the Mille Lacs park. The old
//! Route18 edge advertised ten more dry exits onto actual park forest walls.
//! Continue the park's pine bank with native half-floor/half-forest blocks,
//! closing ONLY those invalid edge quadrants. The inner path and all water,
//! actor, reward, gate and seam-address metadata remain intact.
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use crystal_core::state::{GameState, OverworldMemory};

const ROUTE: &str = "MnR18C01R00";
const PARK: &str = "MnMilleLacs";
const EDGE_X: u16 = 7; // native metatile; x=14 west floor, x=15 east forest
const ROWS: [u16; 5] = [4, 6, 7, 8, 9];
const OLD: u16 = 0x02;
const BANK: u16 = 0xd7; // actual Route18 native pine-edge donor at C00 (2,3)

fn at<'a>(data: &'a GameDataSet, m: &MapModule, x: u16, y: u16) -> Option<&'a str> {
    if x >= m.attributes.width * 2 || y >= m.attributes.height * 2 {
        return None;
    }
    let b = m
        .blocks
        .get(usize::from(y / 2) * usize::from(m.attributes.width) + usize::from(x / 2))?;
    data.tilesets
        .get(&m.attributes.tileset_name)?
        .collision
        .get(&format!("{b:02x}"))?
        .get(usize::from(2 * (y % 2) + x % 2))
        .map(String::as_str)
}

impl GameDataSet {
    pub fn materialize_route18_mille_seam(&mut self) -> Result<()> {
        let prior = self
            .maps
            .get(ROUTE)
            .context("Mille Lacs route edge")?
            .clone();
        let park = self.maps.get(PARK).context("Mille Lacs park edge")?;
        ensure!(
            prior.attributes.tileset_name == "mn_r18_shore"
                && (prior.attributes.width, prior.attributes.height) == (8, 44)
                && (park.attributes.width, park.attributes.height) == (24, 28)
                && prior
                    .attributes
                    .connections
                    .iter()
                    .any(|c| c.direction == "east" && c.target_map == PARK && c.offset == -1)
                && park
                    .attributes
                    .connections
                    .iter()
                    .any(|c| c.direction == "west" && c.target_map == ROUTE && c.offset == 1),
            "native Mille Lacs paired seam geometry"
        );
        // The real arrival cutscene belongs to the two original through lanes.
        for (x, y) in [(1, 12), (1, 13), (3, 12), (3, 13)] {
            ensure!(
                park.events
                    .coord_events
                    .iter()
                    .any(|e| (e.x, e.y) == (x, y) && e.script_name == "MnN2OptionalMilleEntry"),
                "native park arrival trigger"
            );
        }
        for y in 8..=19 {
            ensure!(
                at(self, park, 0, y + 2)
                    == Some(if matches!(y, 10 | 11) {
                        "FLOOR"
                    } else {
                        "WALL"
                    }),
                "actual Mille Lacs destination preimage y={}",
                y + 2
            );
        }
        for y in 10..=11 {
            ensure!(
                at(self, &prior, 14, y) == Some("FLOOR")
                    && at(self, &prior, 15, y) == Some("FLOOR"),
                "original two-tile route entrance"
            );
        }
        let kinds = &self.tilesets[&prior.attributes.tileset_name].collision;
        ensure!(
            kinds["02"] == ["FLOOR", "FLOOR", "FLOOR", "FLOOR"]
                && kinds["d7"] == ["FLOOR", "WALL", "FLOOR", "WALL"],
            "native half-pine seam donor"
        );
        let mut room = prior.clone();
        for y in ROWS {
            let i = usize::from(y) * 8 + usize::from(EDGE_X);
            ensure!(
                matches!(room.blocks[i], OLD | BANK),
                "Mille source edge {EDGE_X},{y}: {:02x}",
                room.blocks[i]
            );
            for dy in 0..2 {
                for x in [14u16, 15] {
                    let p = (x, y * 2 + dy);
                    ensure!(
                        !room.objects.iter().any(|o| (o.x, o.y) == p
                            || (o.x.abs_diff(p.0) < o.move_range_x.max(1)
                                && o.y.abs_diff(p.1) < o.move_range_y.max(1)))
                            && !room.events.bg_events.iter().any(|e| (e.x, e.y) == p)
                            && !room.events.coord_events.iter().any(|e| (e.x, e.y) == p)
                            && !room.events.warps.iter().any(|e| (e.x, e.y) == p)
                            && !room
                                .script_block_changes
                                .iter()
                                .any(|e| (e.x / 2, e.y / 2) == (EDGE_X, y)),
                        "protected native route seam actor/event {p:?}"
                    );
                }
            }
            room.blocks[i] = BANK;
        }
        ensure!(
            room.attributes == prior.attributes
                && room.objects == prior.objects
                && room.events == prior.events
                && room.scripts == prior.scripts,
            "Mille Lacs false-exit repair may not change story or true seam addresses"
        );
        for y in 0..88 {
            for x in 0..16 {
                let old = at(self, &prior, x, y);
                let new = at(self, &room, x, y);
                if x == 15 && ROWS.contains(&(y / 2)) {
                    ensure!(new == Some("WALL"), "false exit remains");
                } else {
                    ensure!(new == old, "unrelated collision changed {x},{y}");
                }
            }
        }
        let label = room
            .attributes
            .blocks_label
            .clone()
            .context("native route seam block label")?;
        self.map_blocks.insert(
            label,
            encode_base64_bytes(
                &room
                    .blocks
                    .iter()
                    .copied()
                    .map(u8::try_from)
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
        );
        self.maps.insert(ROUTE.into(), room);
        Ok(())
    }

    /// Only a legacy checkpoint on one of ten exact new eastern pine tiles
    /// needs repair. The immediate west quadrant remains ordinary floor.
    pub fn restore_route18_mille_seam_landing(&self, state: &mut GameState) {
        let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld else {
            return;
        };
        if map_name != ROUTE || tile.x != 15 {
            return;
        }
        let Ok(y) = u16::try_from(tile.y) else {
            return;
        };
        if !ROWS.contains(&(y / 2)) {
            return;
        }
        let Some(m) = self.maps.get(ROUTE) else {
            return;
        };
        if m.blocks.get(usize::from(y / 2) * 8 + usize::from(EDGE_X)) == Some(&BANK)
            && at(self, m, 14, y) == Some("FLOOR")
        {
            tile.x = 14;
        }
    }
}
