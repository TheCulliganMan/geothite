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
    for row in room.rows {
        ensure!(row.len() == room.rows[0].len(), "ragged {bank}: {row}");
        for symbol in row.bytes() {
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
    let ramps = [
        room.floor_color,
        "RGB 26,30,31, 15,20,23, 8,12,16, 3,5,9",  // steel
        "RGB 31,31,24, 31,22,7, 19,10,3, 6,5,7",   // brass
        "RGB 31,27,24, 31,10,8, 18,3,4, 6,2,5",    // stop
        "RGB 26,31,31, 9,26,28, 3,15,18, 2,6,12",  // channel
        "RGB 30,31,21, 12,30,16, 3,15,10, 2,6,8",  // clear
        "RGB 31,26,18, 25,14,8, 14,8,7, 6,4,7",    // copper
        "RGB 31,29,31, 19,18,30, 10,9,19, 3,4,11", // induction
    ];
    files.insert(
        format!("gfx/tilesets/{bank}.pal"),
        ramps.join("\n").into_bytes(),
    );
    Ok(blocks)
}

fn common(ch: u8) -> Option<Block> {
    Some(match ch {
        b'#' => Block::solid(1, 3),
        b'.' | b'-' | b':' => deck(ch),
        b'|' | b'!' => conduit(ch == b'!'),
        b'=' | b'_' => beam(ch == b'_'),
        b'P' => passage(),
        b'S' => stairs("SLUICE"),
        b'T' => stairs("MOTOR"),
        b'U' => stairs("LIFT"),
        b'I' => stairs("INTAKE"),
        _ => return None,
    })
}

pub(super) fn deck(kind: u8) -> Block {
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
        if kind == b'-' {
            b.fill(p, 1, 16, 4, 2);
            b.fill(p + 2, 2, 11, 1, 0);
            for x in (3..14).step_by(3) {
                b.fill(p + x, 26, 1, 4, 2);
            }
        } else if kind == b':' {
            b.fill(1, p, 4, 16, 2);
            b.fill(2, p + 2, 1, 11, 0);
            for y in (3..14).step_by(3) {
                b.fill(26, p + y, 4, 1, 2);
            }
        }
    }
    b
}

fn conduit(right: bool) -> Block {
    let mut b = Block::solid(1, 3);
    let base = if right { 0 } else { 8 };
    for x in [base + 1, base + 15] {
        b.fill(x, 0, 8, 32, 2);
        b.fill(x + 2, 0, 3, 32, 1);
        b.fill(x + 2, 0, 1, 32, 0);
        b.fill(x - 1, 10, 10, 6, 3);
        b.fill(x - 1, 11, 10, 4, 1);
        b.dot(x + 1, 12, 3);
        b.dot(x + 6, 12, 3);
    }
    b.fill(base + 11, 0, 2, 32, 2);
    b.ink[base / 8 + 1] = 6;
    b
}

fn beam(bottom: bool) -> Block {
    let mut b = Block::solid(1, 3);
    for y in [2, 18] {
        b.fill(0, y, 32, 6, 2);
        b.fill(0, y + 1, 32, 2, 1);
        b.fill(12, y, 6, 6, 3);
        b.fill(13, y, 4, 5, 1);
        b.dot(14, y + 1, 0);
    }
    if !bottom {
        for x in [0, 16] {
            for n in 0..8 {
                b.fill(x + 7 - n, 9 + n, 3, 1, 2);
                b.fill(x + 6 + n, 9 + n, 3, 1, 1);
            }
        }
        b.ink[12..].fill(4);
        b.fill(5, 26, 22, 4, 2);
        b.fill(7, 27, 18, 2, 1);
        b.fill(9, 27, 14, 1, 0);
    }
    b
}

fn passage() -> Block {
    let mut b = deck(b':');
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
    let mut b = deck(b'.');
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
