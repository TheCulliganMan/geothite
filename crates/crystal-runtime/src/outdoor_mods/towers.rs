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
                    && blocks.iter().all(|&b| uniform(b, if b == 0x35 { "WATER" } else { "FLOOR" }))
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
