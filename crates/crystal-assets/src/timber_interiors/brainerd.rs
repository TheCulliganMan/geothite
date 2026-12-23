//! Pine Camp, the gym terrace and the road behind the water tower.
//! Furniture and movement share the same drawing. Each dot is a walkable
//! square. The paired exit replaces the two south-center floor squares.
use anyhow::{Context, Result, bail, ensure};

use super::{Collection, Interior};

pub(crate) struct Home {
    pub(crate) name: &'static str,
    pub(crate) constant: &'static str,
    pub(crate) door: (u16, u16),
    pub(crate) resident: (&'static str, u16, u16),
    pub(crate) read: (u16, u16),
    palette: &'static str,
    mat: [&'static str; 2],
    drawing: [&'static str; 8],
}

// Order is persistent. Append any future entries after the creel maker.
pub(crate) const HOMES: &[Home] = &[
    Home {
        name: "MnBrainerdPaddleHome",
        constant: "MN_BRAINERD_PADDLE_HOME",
        door: (15, 9),
        resident: ("SPRITE_SAILOR", 6, 3),
        read: (3, 4),
        palette: "harbor",
        mat: ["indigoExitL", "indigoExitR"],
        drawing: [
            "displaymallet timber displaypaddle lakeView4x0A lakeView4x0B lakeView4x0C lakeView4x0D oars timber displayboat",
            "planes toolsTable . . . . . . canoeRackLeft canoeRackRight",
            "caseboatA caseboatB . . . . . . . shadow",
            "caseboatC caseboatD . leftBenchboat rightBenchpaddle . . . . shadow",
            "shadow . . leftApronmallet rightAprongear . . . . shadow",
            "shadow . . . . . . . . shadow",
            "nets travelChest . . . . . . mplsHeadboardLeft mplsHeadboardRight",
            "shadow shadow . . . . . . mplsQuiltLeft mplsQuiltRight",
        ],
    },
    Home {
        name: "MnBrainerdGrowerHome",
        constant: "MN_BRAINERD_GROWER_HOME",
        door: (21, 9),
        resident: ("SPRITE_GRANNY", 3, 3),
        read: (8, 1),
        palette: "orchard",
        mat: ["spruceExitL", "spruceExitR"],
        drawing: [
            "timber displayspade fieldView4x0A fieldView4x0B fieldView4x0C fieldView4x0D displayfruit timber displayjar timber",
            "peaBox gardenTools . . . . . . pickles sideboard",
            "shadow . . . . . mplsVine mplsBlooms . shadow",
            "shadow . . . . . mplsPotStand mplsPotEnd . shadow",
            "shadow . mplsOrchard mplsSquash . . . . . shadow",
            "shadow . mplsPotStand mplsPotEnd . . . . . shadow",
            "shadow . . . . . . . troughpotrose troughpotdaisy",
            "shadow . . . . . . . shadow shadow",
        ],
    },
    Home {
        name: "MnBrainerdTrailCafe",
        constant: "MN_BRAINERD_TRAIL_CAFE",
        door: (27, 9),
        resident: ("SPRITE_POKEFAN_F", 5, 3),
        read: (6, 3),
        palette: "midway",
        mat: ["cranberryExitL", "cranberryExitR"],
        drawing: [
            "displaybread displaypie timber woodView4x0A woodView4x0B woodView4x0C woodView4x0D timber displayclock displaycup",
            "stove pitcher . . . . . . sideboard flourBin",
            "shadow . . . . . storeBread storeTill storeFlasks storeEnd",
            "shadow . . . . . storeOak storeOak storeOak storeOakEnd",
            "shadow . leftBenchbread rightBenchmug . . . . . shadow",
            "shadow . leftApronmug rightApronbread . . . . . shadow",
            "shadow . cafeStool cafeStool . . . . . shadow",
            "shadow . . . . . . . . shadow",
        ],
    },
    Home {
        name: "MnBrainerdCoachHouse",
        constant: "MN_BRAINERD_COACH_HOUSE",
        door: (21, 35),
        resident: ("SPRITE_YOUNGSTER", 5, 3),
        read: (2, 3),
        palette: "brickyard",
        mat: ["flaxExitL", "flaxExitR"],
        drawing: [
            "displayfloat displayprize timber displayclock woodView2x0A woodView2x0B portrait timber displayboots displaymitten",
            "mplsBallPair keys . . . . . . travelChest mplsGlove",
            "shadow shadow mplsHeadboardLeft mplsHeadboardRight . . . . . shadow",
            "shadow shadow mplsQuiltLeft mplsQuiltRight . . . . . shadow",
            "shadow . . . . . leftBenchboots rightBenchmap . shadow",
            "shadow . . . . . leftApronlamp rightApronbox . shadow",
            "shadow . . . . . . . . shadow",
            "shadow . . . . . . . . shadow",
        ],
    },
    Home {
        name: "MnBrainerdQuiltHouse",
        constant: "MN_BRAINERD_QUILT_HOUSE",
        door: (37, 33),
        resident: ("SPRITE_TEACHER", 3, 4),
        read: (6, 4),
        palette: "studio",
        mat: ["violetExitL", "violetExitR"],
        drawing: [
            "displayloom timber displaythread fieldView3x0A fieldView3x0B fieldView3x0C timber displaycloth timber displaylamp",
            "spools loom . . . . . . walnutDrawers books",
            "shadow . . . . . . . wovenloon2A wovenloon2B",
            "shadow . . . . leftBenchthread rightBenchcloth . wovenloon2C wovenloon2D",
            "shadow . . . . leftApronloom rightAproncloth . . shadow",
            "shadow . . . . . . . . shadow",
            "mplsHeadboardLeft mplsHeadboardRight . . . . . . . shadow",
            "mplsQuiltLeft mplsQuiltRight . . . . . . . shadow",
        ],
    },
    Home {
        name: "MnBrainerdCreelHome",
        constant: "MN_BRAINERD_CREEL_HOME",
        door: (43, 31),
        resident: ("SPRITE_FISHING_GURU", 6, 4),
        read: (2, 1),
        palette: "pine",
        mat: ["spruceExitL", "spruceExitR"],
        drawing: [
            "timber displaytrout timber displayfloat lakeView4x0A lakeView4x0B lakeView4x0C lakeView4x0D displayloon timber",
            "nets travelChest ledger paper . . . . oars nets",
            "shadow . . . . . . . casegearA casegearB",
            "shadow . . . . . . . casegearC casegearD",
            "shadow . leftBenchbait rightBenchreel . . . . . shadow",
            "shadow . leftApronreel rightApronbait . . . . . shadow",
            "shadow . . . . . . . mplsHeadboardLeft mplsHeadboardRight",
            "shadow . . . . . . . mplsQuiltLeft mplsQuiltRight",
        ],
    },
];

pub(super) fn home(name: &str) -> Option<&'static Home> {
    HOMES.iter().find(|room| room.name == name)
}

impl Home {
    /// Use only the installed house sheet's plain walls, floors and door.
    pub(crate) fn blocks(&self) -> Result<[u8; 20]> {
        let mut masks = [0_u8; 20];
        for (y, row) in self.drawing.iter().enumerate() {
            ensure!(
                row.split_ascii_whitespace().count() == 10,
                "width of {}",
                self.name
            );
            for (x, tile) in row.split_ascii_whitespace().enumerate() {
                if tile != "." {
                    masks[y / 2 * 5 + x / 2] |= 1 << (y % 2 * 2 + x % 2);
                }
            }
        }
        for (i, mask) in masks.iter_mut().enumerate() {
            *mask = match *mask {
                0 if i == 17 => 0x0b,
                0 => 0x00,
                1 => 0x0d,
                2 => 0x0c,
                3 => 0x03,
                4 => 0x02,
                5 => 0x06,
                8 => 0x01,
                10 => 0x07,
                15 => 0x0a,
                _ => bail!("unsupported furniture in {} at block {i}", self.name),
            };
        }
        ensure!(masks[17] == 0x0b, "blocked threshold in {}", self.name);
        Ok(masks)
    }

    pub(super) fn project(
        &self,
        art: &'static Collection,
        tileset: &str,
        width: usize,
        blocks: &[u16],
    ) -> Result<Option<Interior>> {
        if tileset != "house" || width != 5 || self.blocks()?.map(u16::from).as_slice() != blocks {
            return Ok(None);
        }
        let mut cells = Vec::with_capacity(80);
        for (y, row) in self.drawing.iter().enumerate() {
            for (x, tile) in row.split_ascii_whitespace().enumerate() {
                let name = match (x, y, tile) {
                    (4 | 5, 7, _) => self.mat[x - 4],
                    (_, 1, ".") => "pineShade",
                    (1, _, ".") => "oakWest",
                    (8, _, ".") => "oakEast",
                    (_, 7, ".") => "pineSouth",
                    (_, _, ".") if (x + y) % 2 == 0 => "ash",
                    (_, _, ".") => "pine",
                    _ => tile,
                };
                let block = blocks[y / 2 * width + x / 2];
                let palette = match name {
                    "storeBread" | "storeTill" | "storeFlasks" | "storeEnd" | "storeOak"
                    | "storeOakEnd" => "generalStore",
                    "mplsVine" | "mplsBlooms" | "mplsPotStand" | "mplsPotEnd" | "mplsOrchard"
                    | "mplsSquash" => "mplsGarden",
                    _ => self.palette,
                };
                let cell = art
                    .cell(name, block, palette)
                    .with_context(|| format!("missing {name} in {}", self.name))?;
                cells.push(Some(cell));
            }
        }
        Ok(Some(Interior { sheet: None, cells }))
    }
}
