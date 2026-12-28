//! Close only the Iron Range's false dry seam cells. Native two-row
//! pine-edge art continues the forest in the neighboring section,
//! preserving its real entrance lanes and every existing trainer ray.
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use crystal_core::state::{GameState, OverworldMemory};
use std::collections::BTreeMap;

const BANK: &str = "mn_winter_iron_range";
const OLD: u16 = 0x02;
const PINE: u16 = 0xbb;
const W: usize = 32;
const LAST_ROW: usize = 23;

struct Seam {
    source: &'static str,
    destination: &'static str,
    columns: &'static [usize],
}
const SEAMS: &[Seam] = &[
    Seam {
        source: "MnR09C00R00",
        destination: "MnR09C00R01",
        columns: &[24, 25, 28, 29, 30],
    },
    Seam {
        source: "MnR09C01R00",
        destination: "MnR09C01R01",
        // x=2,3 are T05's original DOWN battle ray; x=6,7
        // are the existing Ridge Care post. Mixed path/ledge halves
        // also remain intact, including the six real crossings.
        columns: &[2, 4, 10, 11],
    },
];

fn at<'a>(data: &'a GameDataSet, m: &MapModule, x: u16, y: u16) -> Option<&'a str> {
    if x >= m.attributes.width * 2 || y >= m.attributes.height * 2 {
        return None;
    }
    let index = usize::from(y / 2) * usize::from(m.attributes.width) + usize::from(x / 2);
    let b = m.blocks.get(index)?;
    data.tilesets
        .get(&m.attributes.tileset_name)?
        .collision
        .get(&format!("{b:02x}"))?
        .get(usize::from(2 * (y % 2) + x % 2))
        .map(String::as_str)
}

impl GameDataSet {
    pub fn materialize_route9_iron_seams(
        &mut self,
        files: &BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        let kinds = &self
            .tilesets
            .get(BANK)
            .context("Iron Range seam bank")?
            .collision;
        ensure!(
            kinds["02"] == ["FLOOR"; 4] && kinds["bb"] == ["FLOOR", "FLOOR", "WALL", "WALL"],
            "native Iron Range lawn/half-pine collision"
        );
        let art = files
            .get(&format!("data/tilesets/{BANK}_metatiles.bin"))
            .context("native Iron Range seam artwork")?;
        ensure!(
            art.get(usize::from(PINE) * 16..(usize::from(PINE) + 1) * 16)
                == Some(&[
                    0xe0, 0xe1, 0xe0, 0xe1, 0xe1, 0xe0, 0xe1, 0xe0, 0xe4, 0xe5, 0xe4, 0xe5, 0xe6,
                    0xe7, 0xe6, 0xe7
                ]),
            "native lawn/pine drawing (existing northern shoulder at 14,3)"
        );
        let mut publish = Vec::new();
        for seam in SEAMS {
            let before = self
                .maps
                .get(seam.source)
                .context("Iron Range north section")?;
            let south = self
                .maps
                .get(seam.destination)
                .context("Iron Range south section")?;
            ensure!(
                (before.attributes.width, before.attributes.height) == (32, 24)
                    && (south.attributes.width, south.attributes.height) == (32, 12)
                    && before.attributes.tileset_name == BANK
                    && south.attributes.tileset_name == BANK
                    && before
                        .attributes
                        .connections
                        .iter()
                        .any(|c| c.direction == "south"
                            && c.target_map == seam.destination
                            && c.offset == 0)
                    && south
                        .attributes
                        .connections
                        .iter()
                        .any(|c| c.direction == "north"
                            && c.target_map == seam.source
                            && c.offset == 0),
                "native Iron Range reciprocal route sections"
            );
            let mut room = before.clone();
            for &col in seam.columns {
                // Both corner strips are also real east/west crossings.
                ensure!(
                    col > 0 && col + 1 < W,
                    "preserve perpendicular native connections"
                );
                let i = LAST_ROW * W + col;
                ensure!(
                    matches!(room.blocks[i], OLD | PINE),
                    "Iron Range original seam block {} {col},{} changed",
                    seam.source,
                    LAST_ROW
                );
                for x in (col as u16 * 2)..(col as u16 * 2 + 2) {
                    ensure!(
                        at(self, south, x, 0) == Some("WALL"),
                        "cannot hide an actual Iron Range crossing at {} {x}",
                        seam.destination
                    );
                    for y in [46u16, 47] {
                        ensure!(
                            !before.objects.iter().any(|o| (o.x, o.y) == (x, y)
                                || (o.x.abs_diff(x) < o.move_range_x.max(1)
                                    && o.y.abs_diff(y) < o.move_range_y.max(1)))
                                && !before.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
                                && !before
                                    .events
                                    .coord_events
                                    .iter()
                                    .any(|e| (e.x, e.y) == (x, y))
                                && !before.events.warps.iter().any(|e| (e.x, e.y) == (x, y))
                                && !before
                                    .script_block_changes
                                    .iter()
                                    .any(|e| (e.x / 2, e.y / 2) == (col as u16, LAST_ROW as u16)),
                            "protected Iron Range seam approach {} {x},{y}",
                            seam.source
                        );
                        // Conservative line check protects any explicit ray
                        // and ordinary regional 8-tile cardinal candidates,
                        // not merely the currently visible trainer facing.
                        ensure!(
                            !before
                                .objects
                                .iter()
                                .any(|o| o.object_type == "OBJECTTYPE_TRAINER"
                                    && o.radius > 0
                                    && ((o.x == x && o.y.abs_diff(y) <= o.radius.max(8))
                                        || (o.y == y && o.x.abs_diff(x) <= o.radius.max(8)))),
                            "Iron Range trainer pressure at {} {x},{y}",
                            seam.source
                        );
                    }
                    ensure!(at(self, before, x, 46) == Some("FLOOR"), "old save landing");
                }
                room.blocks[i] = PINE;
            }
            // Everything except these exact outer dry cells retains collision.
            for y in 0..48u16 {
                for x in 0..64u16 {
                    let role = at(self, &room, x, y);
                    if y == 47 && seam.columns.contains(&usize::from(x / 2)) {
                        ensure!(role == Some("WALL"), "false Iron Range exit remains");
                    } else {
                        ensure!(
                            role == at(self, before, x, y),
                            "unrelated Iron Range collision changed"
                        );
                    }
                }
            }
            ensure!(
                room.objects == before.objects
                    && room.events == before.events
                    && room.scripts == before.scripts
                    && room.attributes == before.attributes,
                "Iron Range seam must preserve every native event and connection"
            );
            let label = room
                .attributes
                .blocks_label
                .clone()
                .context("native Iron Range block label")?;
            ensure!(
                self.maps
                    .values()
                    .filter(|m| m.attributes.blocks_label.as_deref() == Some(label.as_str()))
                    .count()
                    == 1,
                "Iron Range block payload is shared"
            );
            publish.push((room, label));
        }
        for (room, label) in publish {
            let bytes = room
                .blocks
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            self.map_blocks.insert(label, encode_base64_bytes(&bytes));
            self.maps.insert(room.id.clone(), room);
        }
        Ok(())
    }

    /// Legacy checkpoints on just these former false seam tiles move one
    /// movement square inward, retaining map, direction and all other state.
    pub fn restore_route9_iron_seam_landing(&self, state: &mut GameState) {
        let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld else {
            return;
        };
        let Some(seam) = SEAMS.iter().find(|s| map_name.as_str() == s.source) else {
            return;
        };
        if tile.y != 47 {
            return;
        }
        let Ok(x) = u16::try_from(tile.x) else {
            return;
        };
        if !seam.columns.contains(&usize::from(x / 2)) {
            return;
        }
        let Some(room) = self.maps.get(seam.source) else {
            return;
        };
        if room.blocks.get(LAST_ROW * W + usize::from(x / 2)) == Some(&PINE)
            && at(self, room, x, 46) == Some("FLOOR")
        {
            tile.y = 46;
        }
    }
}
