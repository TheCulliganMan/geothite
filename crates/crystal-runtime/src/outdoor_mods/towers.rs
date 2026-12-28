//! The tall landmark drawings used to occupy solid blocks all the way up.
//! Restore the terrain under their upper stories before collision, rendering
//! and Guide snapshots borrow the runtime maps. Keep each foundation intact.

use crystal_assets::GameDataSet;

struct Site {
    map: &'static str,
    bank: &'static str,
    // Metatile coordinates and complete source rows, including the foundation.
    origin: (usize, usize),
    rows: &'static [[u16; 2]],
    ground: &'static [[u16; 2]],
}

const HARBOR: Site = Site {
    map: "MnGrandMarais",
    bank: "mn_marais_shore",
    origin: (7, 9),
    rows: &[
        [0xa6, 0xa7],
        [0xaa, 0xab],
        [0xae, 0xaf],
        [0xb1, 0xb2],
        [0xb5, 0xb6],
    ],
    // The beach to the east starts at y=24. Keep the western water lane
    // connected to the lake and the eastern sand connected to the pier.
    ground: &[[0x35, 0x35], [0x35, 0x35], [0x35, 0x35], [0x35, 0x8a]],
};
const SPLIT_NORTH: Site = Site {
    map: "MnR11C00R01",
    bank: "mn_north_shore",
    origin: (25, 21),
    rows: &[[0x08, 0x09], [0x7e, 0x7f], [0x13, 0x0f]],
    ground: &[[1, 1]; 3],
};
const SPLIT_SOUTH: Site = Site {
    map: "MnR11C00R02",
    bank: "mn_north_shore",
    origin: (25, 0),
    rows: &[[0x13, 0x0f], [0x1a, 0x11]],
    ground: &[[1, 1]],
};
const CLOCK: Site = Site {
    map: "MnRochester",
    bank: "johto_modern",
    origin: (5, 10),
    rows: &[[5, 5]; 3],
    ground: &[[1, 1]; 2],
};

impl Site {
    fn matches(&self, data: &GameDataSet) -> bool {
        let Some(map) = data.maps.get(self.map) else {
            return false;
        };
        let Some(bank) = data.tilesets.get(self.bank) else {
            return false;
        };
        let width = usize::from(map.attributes.width);
        let (x, y) = self.origin;
        let uniform = |block: u16, surface: &str| {
            bank.collision
                .get(&format!("{block:02x}"))
                .is_some_and(|row| row.len() == 4 && row.iter().all(|kind| kind == surface))
        };
        map.attributes.tileset_name == self.bank
            && x + 2 <= width
            && self.rows.iter().enumerate().all(|(dy, blocks)| {
                let at = (y + dy) * width + x;
                map.blocks.get(at..at + 2) == Some(blocks.as_slice())
            })
            && self.ground.iter().enumerate().all(|(dy, blocks)| {
                self.rows[dy].iter().all(|&b| uniform(b, "WALL"))
                    && blocks
                        .iter()
                        .all(|&b| uniform(b, if b == 0x35 { "WATER" } else { "FLOOR" }))
            })
    }

    fn restore(&self, data: &mut GameDataSet) {
        let map = data.maps.get_mut(self.map).expect("matching landmark");
        let (x, y) = self.origin;
        for (dy, blocks) in self.ground.iter().enumerate() {
            let at = (y + dy) * usize::from(map.attributes.width) + x;
            map.blocks[at..at + 2].copy_from_slice(blocks);
        }
    }
}

pub(super) fn restore_ground(data: &mut GameDataSet) {
    for site in [HARBOR, CLOCK] {
        if site.matches(data) {
            site.restore(data);
        }
    }
    // Split Rock straddles the route connection. Both halves must match.
    if SPLIT_NORTH.matches(data) && SPLIT_SOUTH.matches(data) {
        SPLIT_NORTH.restore(data);
        SPLIT_SOUTH.restore(data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::{Context, Result};

    #[test]
    #[ignore = "requires CRYSTAL_CINEMATIC_STORY_PACK with verified compact Split Rock coast"]
    fn superior_cave_keeps_real_split_rock_ground_and_trainer_overlay() -> Result<()> {
        let path =
            std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("verified hosted pack")?;
        let pack = crystal_assets::read_verified_compiled_game_pack(path)?;
        let mut data = pack.into_parts().1;
        // This is the actual runtime preimage and actual restoration, not
        // manually changed fixture terrain. Both halves must match first.
        assert!(SPLIT_NORTH.matches(&data) && SPLIT_SOUTH.matches(&data));
        let original = data.maps[SPLIT_SOUTH.map].clone();
        assert_eq!(&original.blocks[25..27], &[0x13, 0x0f]);
        super::super::apply(&mut data);
        let before = data.maps[SPLIT_SOUTH.map].clone();
        let north_before = data.maps[SPLIT_NORTH.map].clone();
        assert_eq!(&before.blocks[25..27], &[1, 1]);
        // Inspect the split payload through the exact production assembler.
        // Remove only the live cache for that inspection, then put the real
        // runtime-restored map back before invoking the cave materializer.
        let cached = data
            .maps
            .remove(SPLIT_SOUTH.map)
            .context("restored shore")?;
        let assembled = data.assemble_map_module_from_compiled_payloads(SPLIT_SOUTH.map)?;
        assert_eq!(
            &assembled.blocks[25..27],
            &[0x13, 0x0f],
            "reproduce stale split block payload after genuine runtime restore"
        );
        data.maps.insert(SPLIT_SOUTH.map.into(), cached);

        data.materialize_superior_ice_cave()?;
        let after = &data.maps[SPLIT_SOUTH.map];
        assert_eq!(after.blocks, before.blocks);
        assert_eq!(after.attributes, before.attributes);
        assert_eq!(after.events.coord_events, before.events.coord_events);
        assert_eq!(after.events.bg_events, before.events.bg_events);
        assert_eq!(after.scenes, before.scenes);
        assert_eq!(after.events.warps.len(), before.events.warps.len() + 2);
        assert!(after.events.warps.starts_with(&before.events.warps));
        assert_eq!(after.objects.len(), before.objects.len() + 1);
        assert!(after.objects.starts_with(&before.objects));
        // Read back independently once more: the serialized authoritative
        // ground must now match the retained live map, not the old wall art.
        let cached = data.maps.remove(SPLIT_SOUTH.map).context("revised shore")?;
        let assembled = data.assemble_map_module_from_compiled_payloads(SPLIT_SOUTH.map)?;
        assert_eq!(assembled.blocks, cached.blocks);
        assert_eq!(assembled.attributes, cached.attributes);
        assert_eq!(assembled.events, cached.events);
        assert_eq!(assembled.objects, cached.objects);
        data.maps.insert(SPLIT_SOUTH.map.into(), cached);
        assert_eq!(data.maps[SPLIT_NORTH.map], north_before);
        assert!(data.maps.contains_key("MnSuperiorIceCave1F"));
        assert!(data.maps.contains_key("MnSuperiorIceCaveB1F"));
        Ok(())
    }
}
