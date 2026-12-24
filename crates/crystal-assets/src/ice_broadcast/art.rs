//! Native two-bank radio equipment, including collision for each 16px cell.
//! The same metatiles drive movement, the room image and the terminal view.
mod console;
mod fixtures;
mod pixels;
mod station;

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use self::pixels::{Block, Sheet};
use crate::GameDataSet;

type Files = BTreeMap<String, Vec<u8>>;

pub(super) fn depot(data: &mut GameDataSet, files: &mut Files) -> Result<()> {
    station::install(data, files)
}

struct Room {
    name: &'static str,
    bank: &'static str,
    rows: &'static [&'static str],
    palette: &'static str,
}

// Each character is one 32px block. The brass signal trunk leads through
// the western racks. Closing both X shutters isolates only the transmitter.
const LINE: Room = Room {
    name: "MnIceLineRoom",
    bank: "mn_ice_line",
    rows: &[
        "#VVTVVTVV#",
        "|A..pWrBr!",
        "|.---X--.!",
        "|vI..WpIv!",
        "|.IrpWrXr!",
        "|.L----J.!",
        "|rWvGrWpW!",
        "|p..U..Wr!",
        "#________#",
    ],
    palette: "RGB 23,28,28, 17,22,24, 13,17,20, 4,6,10",
};

// Three independent decks. The strip above them carries the playback order.
const STUDIO: Room = Room {
    name: "MnIceStudio",
    bank: "mn_ice_studio",
    rows: &[
        "#VaVVVaV#",
        "|r..N..M!",
        "|.s.s.s.!",
        "|.1-2-3.!",
        "|a.raara!",
        "|U..r..a!",
        "#_______#",
    ],
    palette: "RGB 31,26,20, 26,19,16, 21,14,13, 7,5,10",
};

// A clear central aisle frames Bell against the three-part control desk.
const AIR: Room = Room {
    name: "MnIceTransmitter",
    bank: "mn_ice_transmitter",
    rows: &[
        "#VVaTaVV#",
        "|p--N--v!",
        "|r.DMD.r!",
        "|L--C--J!",
        "|vWrIrWp!",
        "|.p.I.v.!",
        "|W..U..r!",
        "#_______#",
    ],
    palette: "RGB 22,27,31, 16,20,26, 12,15,22, 3,4,11",
};

// IDs 1–6 are also used by changeblock. Do not derive them from discovery
// order, since block overrides are persisted by numeric ID in saves.
const SYMBOLS: &[u8] = b"#+OsQmf.U|!V_IT-rWABXGLJNaMD123pvC";

pub(super) fn floor(map: &str) -> (String, u16, Vec<u8>, u8) {
    let room = [LINE, STUDIO, AIR]
        .into_iter()
        .find(|room| room.name == map)
        .expect("broadcast room");
    let blocks = room
        .rows
        .iter()
        .flat_map(|row| row.bytes())
        .map(|ch| {
            SYMBOLS.iter().position(|&s| s == ch).expect("radio block") as u8
        })
        .collect();
    (room.bank.into(), room.rows[0].len() as u16, blocks, 0)
}

pub(super) fn install(data: &mut GameDataSet, files: &mut Files) -> Result<()> {
    for room in [LINE, STUDIO, AIR] {
        ensure!(
            room.rows.iter().all(|row| row.len() == room.rows[0].len()),
            "ragged broadcast room {}",
            room.name
        );
        ensure!(!data.tilesets.contains_key(room.bank), "occupied radio bank");
        let mut sheet = Sheet::new();
        for &symbol in SYMBOLS {
            let needed = room.rows.iter().any(|row| row.as_bytes().contains(&symbol))
                || match room.name {
                    "MnIceLineRoom" => symbol == b'+',
                    "MnIceStudio" => matches!(symbol, b'O' | b'Q'),
                    _ => matches!(symbol, b'm' | b'f'),
                };
            let block = if needed {
                draw(&room, symbol).context("draw radio block")?
            } else {
                Block::solid(1, 3)
            };
            sheet.append(&block)?;
        }
        sheet.publish(data, files, room.bank)?;
        // Eight RGB555 ramps. The floor is deliberately mid-value, the
        // steel dark, and the active controls lighter than any idle rack.
        let colors = [
            room.palette,
            "RGB 25,29,31, 14,19,23, 7,11,16, 2,4,8",
            "RGB 31,30,21, 31,20,5, 20,9,3, 6,4,8",
            "RGB 31,30,26, 31,9,10, 17,3,7, 5,2,7",
            "RGB 26,31,31, 4,26,29, 3,12,17, 1,4,9",
            "RGB 30,31,23, 11,30,16, 3,15,12, 2,5,8",
            "RGB 31,25,18, 23,13,9, 13,6,7, 5,3,8",
            "RGB 29,25,31, 17,14,25, 10,7,16, 4,3,9",
        ];
        files.insert(
            format!("gfx/tilesets/{}.pal", room.bank),
            colors.join("\n").into_bytes(),
        );
    }
    Ok(())
}

fn draw(room: &Room, symbol: u8) -> Result<Block> {
    let studio = room.name == STUDIO.name;
    let air = room.name == AIR.name;
    Ok(match symbol {
        b'#' => Block::solid(1, 3),
        b'.' | b'-' | b'I' | b'L' | b'J' | b'+' | b'C' => fixtures::deck(symbol, studio),
        b'|' | b'!' => fixtures::riser(symbol == b'!', studio),
        b'V' => fixtures::ceiling(studio),
        b'_' => fixtures::rail(),
        b'A' | b'B' | b'U' => fixtures::stairs(symbol, studio),
        b'X' => fixtures::shutter(),
        b'G' => fixtures::post(),
        b'T' => fixtures::mast(),
        b'r' if studio => console::reels(false),
        b'r' if air => fixtures::coils(),
        b'r' => fixtures::rack(),
        b'p' => fixtures::scope(),
        b'v' => fixtures::gauges(),
        b'W' => fixtures::compressor(),
        b'a' => fixtures::speaker(studio),
        b'N' if studio => console::order(),
        b'N' => console::beacon(),
        b'1'..=b'3' => console::channel(symbol),
        b's' | b'O' => console::patch(symbol == b'O'),
        b'M' if studio => console::recorder(false),
        b'Q' => console::recorder(true),
        b'M' | b'm' => console::mic(symbol == b'm'),
        b'D' | b'f' => console::levels(symbol == b'f'),
        _ => anyhow::bail!("unrecognized broadcast block {symbol}"),
    })
}
