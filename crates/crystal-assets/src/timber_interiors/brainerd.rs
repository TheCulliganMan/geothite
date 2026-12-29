//! Pine Camp, the gym terrace and the road behind the water tower.
//! Dots mark walkable cells. A name after the dot draws a floor detail,
//! including light, trim and rugs. Bare names are solid fixtures.
use anyhow::{Context, Result, bail, ensure};

use super::{Collection, Interior};

pub(crate) const CAFE: &str = "MnBrainerdTrailCafe";

pub(crate) struct Home {
    pub(crate) name: &'static str,
    pub(crate) constant: &'static str,
    pub(crate) door: (u16, u16),
    pub(crate) resident: (&'static str, u16, u16),
    pub(crate) read: (u16, u16),
    palette: &'static str,
    drawing: [&'static str; 8],
}

// Order is persistent. Append any future entries after the creel maker.
pub(crate) const HOMES: &[Home] = &[
    Home {
        name: "MnBrainerdPaddleHome",
        constant: "MN_BRAINERD_PADDLE_HOME",
        door: (15, 9),
        resident: ("SPRITE_SAILOR", 3, 3),
        read: (2, 4),
        palette: "lakePaddle",
        drawing: [
            "lakeShelfA lakeShelfA lakePanel lakeDrapeWest lakePaneA lakePaneB lakeDrapeEast displayclock lakePanel lakePanel",
            "lakeShelfB lakeShelfB .lakeSill .lakeSill .lakeSill .lakeSill .lakeSill .lakeSill toolsTable travelChest",
            ".lakeWest . . . .lakeRay .lakeGlint . . lakeCoverA lakeCoverB",
            ".lakeWest . . . . . . . lakeCoverC lakeCoverD",
            "lakeOarsA lakeOarsB lakeOarsC lakeOarsD . . .lakeShoreA .lakeShoreB .lakeShoreC .lakeEast",
            "lakeOarsE lakeOarsF lakeOarsG lakeOarsH . . .lakeShoreD .lakeShoreE .lakeShoreF .lakeEast",
            ".lakeWest lakeStool . . . . . . . .lakeEast",
            ".lakeSW .lakeFoot .lakeFoot .lakeFoot . . .lakeFoot .lakeFoot .lakeFoot .lakeSE",
        ],
    },
    Home {
        name: "MnBrainerdGrowerHome",
        constant: "MN_BRAINERD_GROWER_HOME",
        door: (21, 9),
        resident: ("SPRITE_GRANNY", 3, 3),
        read: (8, 1),
        palette: "lakeGarden",
        drawing: [
            "lakeShelfA lakePanel lakePaneA lakePaneB lakePaneA lakePaneB lakePaneA lakePaneB displayjar lakeShelfA",
            "lakeShelfB potrose .lakeSill .lakeSill .lakeSill .lakeSill .lakeSill .lakeSill pickles lakeShelfB",
            "lakeLeafA lakeLeafB . .lakeRay .lakeGlint .lakeRay .lakeGlint . lakeCotA potdaisy",
            "lakeLeafC lakeLeafD . . . . . . lakeCotB books",
            ".lakeWest .lakeWeaveA .lakeWeaveB .lakeWeaveC . . lakeBasilA lakeBasilB . .lakeEast",
            ".lakeWest .lakeWeaveD .lakeWeaveE .lakeWeaveF . . lakeBasilC lakeBasilD . .lakeEast",
            ".lakeWest . . . . . . lakeStool . .lakeEast",
            ".lakeSW .lakeFoot .lakeFoot .lakeFoot . . .lakeFoot .lakeFoot .lakeFoot .lakeSE",
        ],
    },
    Home {
        name: CAFE,
        constant: "MN_BRAINERD_TRAIL_CAFE",
        door: (27, 9),
        resident: ("SPRITE_POKEFAN_F", 8, 1),
        read: (6, 2),
        palette: "lakeCafe",
        drawing: [
            "lakeRangeA lakeRangeB lakeDrapeWest lakePaneA lakePaneB lakeDrapeEast displayclock lakePanel lakePanel lakeShelfA",
            "lakeRangeC lakeRangeD .lakeChinaSill .lakeChinaSill .lakeChinaSill .lakeChinaSill .lakeChinaSill .lakeChinaSill .lakeChinaSill lakeShelfB",
            ".lakeChinaWest . . . lakeCakeA lakeCakeB lakeBill lakeMug lakeRegister lakeDrinks",
            ".lakeChinaWest . . . . . . . . lakeCloset",
            ".lakeChinaWest lakeSeat lakeToastA lakeToastB lakeSeat . . . . .lakeChinaEast",
            ".lakeChinaWest . lakeToastC lakeToastD . . . . . .lakeChinaEast",
            ".lakeChinaWest . . . . . . . lakeLeafA lakeLeafB",
            ".lakeChinaSW .lakeChinaFoot .lakeChinaFoot .lakeChinaFoot . . .lakeChinaFoot .lakeChinaFoot lakeLeafC lakeLeafD",
        ],
    },
    Home {
        name: "MnBrainerdCoachHouse",
        constant: "MN_BRAINERD_COACH_HOUSE",
        door: (21, 35),
        resident: ("SPRITE_YOUNGSTER", 3, 3),
        read: (1, 3),
        palette: "lakeRace",
        drawing: [
            "lakePanel lakeCup lakePanel displayclock lakeDrapeWest lakePaneA lakePaneB lakeDrapeEast lakeShelfA lakeShelfA",
            "mplsBallPair mplsGlove .lakeSill .lakeSill .lakeSill .lakeSill .lakeSill .lakeSill lakeShelfB lakeShelfB",
            "lakeCoverA lakeCoverB . . . .lakeRay .lakeGlint . . .lakeEast",
            "lakeCoverC lakeCoverD . . . . . . . .lakeEast",
            ".lakeWest . . . . . lakeRadioA lakeRadioB . .lakeEast",
            ".lakeWest .lakeRaceA .lakeRaceB .lakeRaceC . . lakeRadioC lakeRadioD . .lakeEast",
            ".lakeWest .lakeRaceD .lakeRaceE .lakeRaceF . . . lakeSeat . .lakeEast",
            ".lakeSW .lakeFoot .lakeFoot .lakeFoot . . .lakeFoot .lakeFoot .lakeFoot .lakeSE",
        ],
    },
    Home {
        name: "MnBrainerdQuiltHouse",
        constant: "MN_BRAINERD_QUILT_HOUSE",
        door: (37, 33),
        resident: ("SPRITE_TEACHER", 4, 3),
        read: (6, 5),
        palette: "lakeQuilt",
        drawing: [
            "lakeFabricA lakeShelfA lakeDrapeWest lakePaneA lakePaneB lakeDrapeEast mplsShears lakePanel lakeFabricA lakeFabricA",
            "lakeFabricB lakeShelfB .lakeSill .lakeSill .lakeSill .lakeSill .lakeSill .lakeSill lakeFabricB lakeFabricB",
            ".lakeWest . .lakeRay .lakeGlint . . . . wovenloobit2A wovenloobit2B",
            ".lakeWest . . . . . . . wovenloobit2C wovenloobit2D",
            "lakeCoverA lakeCoverB . .lakeWeaveA .lakeWeaveB .lakeWeaveC lakeSewA lakeSewB . .lakeEast",
            "lakeCoverC lakeCoverD . .lakeWeaveD .lakeWeaveE .lakeWeaveF lakeSewC lakeSewD . .lakeEast",
            ".lakeWest . . . . . . lakeStool . .lakeEast",
            ".lakeSW .lakeFoot .lakeFoot .lakeFoot . . .lakeFoot .lakeFoot .lakeFoot .lakeSE",
        ],
    },
    Home {
        name: "MnBrainerdCreelHome",
        constant: "MN_BRAINERD_CREEL_HOME",
        door: (43, 31),
        resident: ("SPRITE_FISHING_GURU", 5, 3),
        read: (2, 1),
        palette: "lakeCreel",
        drawing: [
            "lakePanel displayrillbow lakePanel lakePanel lakePaneA lakePaneB lakePanel displayclock lakeShelfA lakeShelfA",
            "nets travelChest ledger books .lakeSill .lakeSill .lakeSill .lakeSill lakeShelfB lakeShelfB",
            "lakeTankA lakeTankB . . .lakeRay .lakeGlint . . . .lakeEast",
            "lakeTankC lakeTankD . . . . . . . .lakeEast",
            ".lakeWest . lakeMapA lakeMapB . . . . lakeCoverA lakeCoverB",
            ".lakeWest . lakeMapC lakeMapD . . . . lakeCoverC lakeCoverD",
            ".lakeWest . lakeStool . . . . . . .lakeEast",
            ".lakeSW .lakeFoot .lakeFoot .lakeFoot . . .lakeFoot .lakeFoot .lakeFoot .lakeSE",
        ],
    },
];

pub(super) fn home(name: &str) -> Option<&'static Home> {
    HOMES.iter().find(|room| room.name == name)
}

impl Home {
    /// Match furniture, service counters and the exit to the house collision sheet.
    pub(crate) fn blocks(&self) -> Result<[u8; 20]> {
        let mut masks = [0_u8; 20];
        for (y, row) in self.drawing.iter().enumerate() {
            ensure!(
                row.split_ascii_whitespace().count() == 10,
                "width of {}",
                self.name
            );
            for (x, tile) in row.split_ascii_whitespace().enumerate() {
                if !tile.starts_with('.') {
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
                // The register is a service counter. A customer facing it
                // from the south can speak to the clerk across the till.
                11 if self.name == CAFE && i == 9 => 0x26,
                11 => 0x2f,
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
                    (4, 7, _) => "lakeEntryA",
                    (5, 7, _) => "lakeEntryB",
                    (_, _, ".") if self.name == CAFE => "lakeChina",
                    (_, _, ".") if (x + y) % 2 == 0 => "lakePlankEnd",
                    (_, _, ".") => "lakePlank",
                    _ => tile.strip_prefix('.').unwrap_or(tile),
                };
                let block = blocks[y / 2 * width + x / 2];
                let cell = art
                    .cell(name, block, self.palette)
                    .with_context(|| format!("missing {name} in {}", self.name))?;
                cells.push(Some(cell));
            }
        }
        Ok(Some(Interior { sheet: None, cells }))
    }
}
