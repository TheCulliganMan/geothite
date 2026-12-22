//! Dispatch and the six connected ICE floors. The installed map still owns
//! collision, stairs, lettered warp pads, route clues and every opened lock.

use super::{Collection, Interior};

#[derive(Clone, Copy)]
enum Floor {
    Dispatch,
    Cargo,
    Operations,
    Records,
    Maintenance,
    Transfer,
    Relay,
}

impl Floor {
    fn from_map(map: &str) -> Option<Self> {
        Some(match map {
            "MnMinneapolisDispatchOffice" => Self::Dispatch,
            "MnIceCargoBasement" => Self::Cargo,
            "MnIceOperations" => Self::Operations,
            "MnIceRecords" => Self::Records,
            "MnIceMaintenance" => Self::Maintenance,
            "MnIceTransfer" => Self::Transfer,
            "MnIceRelayFloor" => Self::Relay,
            _ => return None,
        })
    }

    fn plan(self) -> (&'static str, usize, usize, &'static str, &'static str) {
        match self {
            Self::Dispatch => ("mn_northstar_holding", 10, 8, "hqDispatch", "hqICE"),
            Self::Cargo => ("underground", 15, 12, "hqCargo", "hqBAY"),
            Self::Operations => ("mn_ice_headquarters", 16, 12, "hqOperations", "hqOPS"),
            Self::Records => ("mn_ice_headquarters", 16, 12, "hqRecords", "hqLOG"),
            Self::Maintenance => ("mn_ice_headquarters", 16, 12, "hqMaintenance", "hqFIX"),
            Self::Transfer => ("mn_ice_headquarters", 16, 12, "hqTransfer", "hqXFR"),
            Self::Relay => ("facility", 13, 10, "hqRelay", "hqPWR"),
        }
    }

    fn tile(self, block: u16, x: usize, y: usize) -> Option<&'static str> {
        let east = x % 2 == 1;
        let south = y % 2 == 1;
        let (_, _, _, _, sign) = self.plan();
        let plate = if x % 9 == 3 && y % 7 == 4 {
            "hqGrille"
        } else {
            "hqPlate"
        };
        let wall = match (x % 8, south) {
            (4, true) => sign,
            (2 | 6, true) => "hqLight",
            _ => "hqBulkhead",
        };
        // Only the closed shutter gets a reader. Replacement blocks 7
        // (shutter), 5 (cell), 3 (stairs) and 13 (cargo) use native art.
        let shutter = match (east, south) {
            (false, false) => "hqCard",
            (true, false) => "hqBolt",
            _ => "hqDoor",
        };
        Some(match self {
            Self::Dispatch => match block {
                0x43..=0x45 => wall,
                0x46 if south => plate,
                0x46 => match x {
                    8 | 10 => "hqDispatch",
                    9 | 11 => "hqScreen",
                    _ => "hqBulkhead",
                },
                0x0b => match (x, y) {
                    (4, 2) => "hqICE",
                    (5, 2) => "hqBolt",
                    (4 | 5, 3) => "hqDoor",
                    (2 | 6, 2) => "hqDispatch",
                    (3 | 7, 2) => "hqScreen",
                    (2..=7, 3) => "hqKeys",
                    (2, 8) | (3, 10) => "hqScreen",
                    (3, 8) | (2, 10) => "hqLedger",
                    (2 | 3, _) => "hqKeyboard",
                    (_, 12) => "hqFiles",
                    _ => "hqCase",
                },
                0x47 | 0x38 if east => plate,
                0x38 if !south => "hqLatch",
                0x38 | 0x47 => "hqBars",
                0x49 | 0x4a if south => "hqRail",
                0x49 if !east => "hqBars",
                0x49 | 0x4a => plate,
                0x3d => match (east, south) {
                    (false, false) => "hqScreen",
                    (true, false) => "hqDispatchPhone",
                    (false, true) => "hqKeys",
                    (true, true) => "hqLedger",
                },
                0x48 => match (x, y) {
                    (10 | 11, 13) => "hqDispatchLine",
                    (5, 4) | (9, 12) => "hqArrow",
                    (5, 5..=7) | (10, 8..=12) => "hqRiser",
                    (6..=10, 7) | (8 | 9, 13) => "hqBus",
                    (13, 4..=7) => "hqTrack",
                    _ => plate,
                },
                _ => return None,
            },
            Self::Cargo => match block {
                0x40..=0x43 | 0x2c => wall,
                0x44..=0x46 if !south => "hqBulkhead",
                0x44 | 0x47 if !east => "hqPipe",
                0x46 | 0x4a if east => "hqPipe",
                0x44..=0x48 | 0x4a => match (x, y) {
                    (23, 14..=15) | (5, 4..=17) => "hqRiser",
                    (20..=23, 18) | (6..=13, 9) => "hqBus",
                    (23, 19) => "hqArrow",
                    _ => plate,
                },
                0x58 => {
                    if south {
                        "hqBus"
                    } else {
                        plate
                    }
                }
                0x0b => match (east, south, (x / 2 + y / 2) % 3) {
                    (true, false, 0) => "hqParcel",
                    (false, true, 1) => "hqCase",
                    (_, _, 2) => "hqLocker",
                    _ => "hqFreight",
                },
                0x57 => {
                    if south {
                        "hqCase"
                    } else {
                        "hqParcel"
                    }
                }
                // The feed breaker retracts only these two grilles. Matching
                // blocks beside the stairs are fixed, with no card readers.
                0x38 => match (x / 2, y / 2, east, south) {
                    (11, 3, _, true) | (4, 8, _, true) => "hqDoor",
                    (11, 3, true, _) | (4, 8, true, _) => "hqBolt",
                    (11, 3, _, _) | (4, 8, _, _) => "hqGauge",
                    _ => "hqBulkhead",
                },
                0x2b => match (east, south) {
                    (false, false) => "hqGauge",
                    (true, false) | (true, true) => "hqSwitch",
                    (false, true) => "hqPipe",
                },
                // Keep the evidence marker and its bank of two screens.
                0x56 => {
                    if south {
                        "hqKeys"
                    } else {
                        "hqScreen"
                    }
                }
                _ => return None,
            },
            Self::Relay => match block {
                0x56..=0x58 => wall,
                0x28 if !south => {
                    if east {
                        "hqSwitch"
                    } else {
                        "hqBolt"
                    }
                }
                0x28 => "hqTrack",
                0x59 | 0x5a | 0x5c if !south => "hqBulkhead",
                0x59 | 0x5d if !east => "hqPipe",
                0x60 if east => "hqPipe",
                0x63 if south => "hqBulkhead",
                0x59 | 0x5a | 0x5d | 0x5e | 0x60 | 0x63 => match (x, y) {
                    (20, 4..=10) => "hqRiser",
                    (5..=11 | 13..=17, 10) => "hqBus",
                    (21, 5) | (12, 10) => "hqArrow",
                    _ => plate,
                },
                0x5b => match (east, south, y % 4) {
                    (true, false, 0) => "hqGauge",
                    (false, _, _) => "hqRelay",
                    _ => "hqServer",
                },
                0x5f => {
                    if east {
                        "hqPipe"
                    } else {
                        "hqTurbine"
                    }
                }
                _ => return None,
            },
            _ => match block {
                0x6c..=0x6f => wall,
                0x57..=0x5a => match (self, x, y) {
                    (Self::Operations, 15, 4)
                    | (Self::Records, 13, 4)
                    | (Self::Maintenance, 11, 6)
                    | (Self::Transfer, 13, 6) => "hqArrow",
                    (Self::Records, 24..=26, 3) => "hqTrack",
                    _ => plate,
                },
                0x68..=0x6b => {
                    if matches!(
                        (self, y),
                        (Self::Operations, 14)
                            | (Self::Records, 12 | 16)
                            | (Self::Maintenance, 8)
                            | (Self::Transfer, 14)
                    ) {
                        "hqBus"
                    } else if east {
                        "hqRiser"
                    } else {
                        plate
                    }
                }
                0x19 => shutter,
                0x47 => match (east, south) {
                    (false, false) => sign,
                    (true, false) => "hqGauge",
                    (false, true) => "hqServer",
                    (true, true) => "hqTurbine",
                },
                0x5b => match (east, south, y % 4) {
                    (true, false, 0) => "hqDispatch",
                    (_, false, _) => "hqScreen",
                    (true, true, _) => "hqKeys",
                    _ => "hqServer",
                },
                0x5c => {
                    if east {
                        "hqPipe"
                    } else if south {
                        "hqTurbine"
                    } else {
                        "hqGauge"
                    }
                }
                0x5d => {
                    if south {
                        "hqCase"
                    } else {
                        "hqFiles"
                    }
                }
                0x5e => {
                    if south {
                        "hqRail"
                    } else {
                        "hqLocker"
                    }
                }
                0x28 | 0x46 | 0x56 if south => plate,
                0x28 | 0x46 | 0x56 => {
                    if east {
                        "hqLedger"
                    } else {
                        "hqScreen"
                    }
                }
                0x06 => {
                    if south {
                        "hqFiles"
                    } else {
                        "hqCase"
                    }
                }
                0x12 => {
                    if east {
                        "hqScreen"
                    } else {
                        "hqDispatch"
                    }
                }
                0x13 => {
                    if east {
                        "hqKeys"
                    } else {
                        "hqLedger"
                    }
                }
                0x16 => {
                    if south {
                        "hqTurbine"
                    } else {
                        "hqPipe"
                    }
                }
                // The west desk is the evidence, with its own native marker.
                0x60 | 0x62 | 0x64 | 0x66 => {
                    if south {
                        "hqKeys"
                    } else {
                        "hqScreen"
                    }
                }
                _ => return None,
            },
        })
    }
}

/// Whether this dungeon has an illustrated dispatch or headquarters floor.
pub fn headquarters(map: &str) -> bool {
    Floor::from_map(map).is_some()
}

pub(super) fn project(
    art: &'static Collection,
    map: &str,
    tileset: &str,
    width: usize,
    blocks: &[u16],
) -> Option<Interior> {
    let floor = Floor::from_map(map)?;
    let (source, columns, rows, palette, _) = floor.plan();
    if source != tileset || width != columns || blocks.len() != rows * columns {
        return None;
    }
    let mut cells = vec![None; blocks.len() * 4];
    for (i, cell) in cells.iter_mut().enumerate() {
        let (x, y) = (i % (width * 2), i / (width * 2));
        let block = blocks[y / 2 * width + x / 2];
        if let Some(tile) = floor.tile(block, x, y) {
            *cell = Some(art.cell(tile, block, palette)?);
        }
    }
    Some(Interior { sheet: None, cells })
}
