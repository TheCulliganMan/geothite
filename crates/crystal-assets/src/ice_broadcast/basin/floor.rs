//! Recessed amber deck edging and dark, impassable utility galleries carry
//! across all three rooms. Every tile uses the normal two-bank native sheet.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use super::super::art::pixels::{FLOOR, LADDER, Sheet, WALL};
use super::{Block, Level};
use crate::GameDataSet;

pub(super) fn install(
    data: &mut GameDataSet,
    files: &mut BTreeMap<String, Vec<u8>>,
    room: &Level,
    bank: &str,
) -> Result<Vec<u8>> {
    ensure!(!data.tilesets.contains_key(bank), "occupied {bank}");
    let mut sheet = Sheet::new();
    let mut blocks = Vec::new();
    for (y, row) in room.rows.iter().enumerate() {
        ensure!(row.len() == room.rows[0].len(), "ragged {bank}: {row}");
        for (x, symbol) in row.bytes().enumerate() {
            let symbol = if room.id == super::RESERVOIR {
                symbol
            } else {
                super::scenery::surface(room.rows, x, y, symbol)
            };
            let id = room
                .symbols
                .iter()
                .position(|&ch| ch == symbol)
                .context("pump layout")?;
            blocks.push(u8::try_from(id)?);
        }
    }
    for &ch in room.symbols {
        let block = (room.draw)(ch)
            .or_else(|| common(ch))
            .with_context(|| format!("missing {bank} fixture {}", char::from(ch)))?;
        sheet
            .append(&block)
            .with_context(|| format!("{bank} fixture {}", char::from(ch)))?;
    }
    sheet.publish(data, files, bank)?;
    files.insert(
        format!("gfx/tilesets/{bank}.pal"),
        room.ramps.join("\n").into_bytes(),
    );
    Ok(blocks)
}

fn common(ch: u8) -> Option<Block> {
    Some(match ch {
        b'#' => Block::solid(1, 3),
        b'P' => passage(),
        b'U' => stairs("LIFT"),
        b'I' => stairs("INTAKE"),
        _ => return None,
    })
}

fn deck(edge: bool) -> Block {
    let mut b = Block::solid(0, 1);
    b.collision = [FLOOR; 4];
    for x in [0, 16] {
        for y in [0, 16] {
            b.fill(x, y, 16, 1, 2);
            b.fill(x, y, 1, 16, 2);
            b.dot(x + 2, y + 2, 0);
            b.dot(x + 14, y + 14, 2);
        }
    }
    for p in [0, 16] {
        if edge {
            b.fill(1, p, 4, 16, 2);
            b.fill(2, p + 2, 1, 11, 0);
            for y in (3..14).step_by(3) {
                b.fill(26, p + y, 4, 1, 2);
            }
        }
    }
    b
}

fn passage() -> Block {
    let mut b = deck(true);
    b.collision = [WALL, FLOOR, WALL, FLOOR];
    for y in [0, 8, 16, 24] {
        b.ink[y / 2] = 1;
        b.ink[y / 2 + 1] = 2;
        b.fill(0, y, 16, 8, 3);
        b.fill(0, y + 1, 8, 5, 2);
        b.fill(0, y + 2, 8, 1, 1);
        for i in 0..4 {
            b.fill(9 + i, y + i, 3, 1, 1);
            b.fill(9 + i, y + 7 - i, 3, 1, 1);
        }
    }
    b
}

pub(super) fn stairs(name: &str) -> Block {
    let mut b = deck(false);
    b.collision[3] = LADDER;
    if name == "LIFT" {
        b.ink[0] = 2;
        b.ink[4] = 2;
        b.fill(1, 0, 6, 16, 3);
        for n in [2, 9] {
            b.stamp(1, n, &["..11..", ".1111.", "11..11", "......"]);
        }
    } else {
        b.collision[..2].fill(WALL);
        b.ink[..8].fill(4);
        b.rim(0, 0, 32, 16, 3);
        let x = 16 - name.len() * 2;
        b.word(x, 6, name, 0);
    }
    for i in [10, 11, 14, 15] {
        b.ink[i] = 2;
    }
    b.rim(16, 16, 16, 16, 3);
    for n in 0..4 {
        b.fill(19 + n, 19 + n * 3, 10 - n * 2, 2, 2);
        b.fill(19 + n, 19 + n * 3, 10 - n * 2, 1, 0);
    }
    b
}
