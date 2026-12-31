//! Decode independent large CBOR fields on native cores. The regular reader
//! handles alternate encodings and all diagnostics. Both paths feed the same
//! identity, audio and semantic checks with a fully owned CompiledGamePack.

use std::collections::BTreeMap;
use std::ops::Range;
use std::thread;

use serde::de::DeserializeOwned;

use crate::{CompiledGamePack, pack_load_trace};

// Locate complete CBOR items. Never look for field names in arbitrary
// bytes: images, scripts and strings can contain any of the key sequences.
struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(len)?;
        let bytes = self.bytes.get(self.pos..end)?;
        self.pos = end;
        Some(bytes)
    }

    #[inline]
    fn header(&mut self) -> Option<(u8, usize)> {
        let byte = self.take(1)?[0];
        let argument = match byte & 31 {
            n @ 0..=23 => usize::from(n),
            24 => usize::from(self.take(1)?[0]),
            25 => usize::from(u16::from_be_bytes(self.take(2)?.try_into().ok()?)),
            26 => u32::from_be_bytes(self.take(4)?.try_into().ok()?) as usize,
            27 => usize::try_from(u64::from_be_bytes(self.take(8)?.try_into().ok()?)).ok()?,
            _ => return None,
        };
        Some((byte >> 5, argument))
    }

    fn item(&mut self) -> Option<Range<usize>> {
        let start = self.pos;
        self.skip(0)?;
        Some(start..self.pos)
    }

    fn skip(&mut self, depth: u8) -> Option<()> {
        if depth >= 64 {
            return None;
        }
        let mut remaining = 1usize;
        while remaining > 0 {
            remaining -= 1;
            // Vec<u8> files use arrays of one- and two-byte integers.
            match *self.bytes.get(self.pos)? {
                // Flattened serde records use indefinite maps. Consume the
                // matching break only at the boundary between whole items.
                0x9f | 0xbf => {
                    self.pos += 1;
                    while *self.bytes.get(self.pos)? != 0xff {
                        self.skip(depth + 1)?;
                    }
                    self.pos += 1;
                    continue;
                }
                0..=23 => {
                    self.pos += 1;
                    continue;
                }
                24 => {
                    self.take(2)?;
                    continue;
                }
                _ => {}
            }
            let (kind, n) = self.header()?;
            match kind {
                2 | 3 => {
                    self.take(n)?;
                }
                4 => remaining = remaining.checked_add(n)?,
                5 => remaining = remaining.checked_add(n.checked_mul(2)?)?,
                6 => remaining = remaining.checked_add(1)?,
                _ => {}
            }
        }
        Some(())
    }

    fn map_len(&mut self) -> Option<usize> {
        let (kind, count) = self.header()?;
        (kind == 5).then_some(count)
    }

    fn seek_field(&mut self, count: &mut usize, wanted: &[u8]) -> Option<()> {
        while *count > 0 {
            *count -= 1;
            let (kind, len) = self.header()?;
            if kind != 3 {
                return None;
            }
            if self.take(len)? == wanted {
                return Some(());
            }
            self.item()?;
        }
        None
    }
}

fn read<T: DeserializeOwned>(mut bytes: &[u8]) -> Option<T> {
    let value = ciborium::from_reader(&mut bytes).ok()?;
    bytes.is_empty().then_some(value)
}

fn worker<'scope, T: DeserializeOwned + Send + 'scope>(
    scope: &'scope thread::Scope<'scope, '_>,
    bytes: &'scope [u8],
) -> Option<thread::ScopedJoinHandle<'scope, Option<T>>> {
    thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn_scoped(scope, move || read(bytes))
        .ok()
}

pub(super) fn decode(payload: &[u8]) -> Option<CompiledGamePack> {
    let _trace = pack_load_trace::Span::new("pack.decode_cbor");
    let mut cursor = Cursor { bytes: payload, pos: 0 };
    let mut pack_fields = cursor.map_len()?;
    cursor.seek_field(&mut pack_fields, b"data")?;
    let mut data_fields = cursor.map_len()?;
    cursor.seek_field(&mut data_fields, b"maps")?;
    thread::scope(|scope| {
        // Start decoding each field immediately. Scanning the remaining
        // values can overlap the largest map and script allocations.
        let maps = cursor.item()?;
        let map_task = worker(scope, &payload[maps.clone()])?;
        cursor.seek_field(&mut data_fields, b"map_scripts")?;
        let scripts = cursor.item()?;
        let script_task = worker(scope, &payload[scripts.clone()])?;
        cursor.seek_field(&mut data_fields, b"audio")?;
        let audio = cursor.item()?;
        let audio_task = worker(scope, &payload[audio.clone()])?;
        for _ in 0..data_fields {
            cursor.item()?;
            cursor.item()?;
        }
        cursor.seek_field(&mut pack_fields, b"runtime_files")?;
        let files = cursor.item()?;
        let encoded = &payload[files.clone()];
        let file_task = thread::Builder::new()
            .spawn_scoped(scope, move || read_files(encoded).or_else(|| read(encoded)))
            .ok()?;

        // Preserve enclosing keys and counts for serde's structural checks.
        let mut rest = Vec::with_capacity(
            payload.len() - maps.len() - scripts.len() - audio.len() - files.len() + 4,
        );
        let mut offset = 0;
        for (range, empty) in [(maps, 0xa0), (scripts, 0xa0), (audio, 0x80), (files, 0xa0)] {
            rest.extend_from_slice(&payload[offset..range.start]);
            rest.push(empty);
            offset = range.end;
        }
        rest.extend_from_slice(&payload[offset..]);
        let mut pack: CompiledGamePack = read(&rest)?;
        pack.data.maps = map_task.join().ok()??;
        pack.data.map_scripts = script_task.join().ok()??;
        pack.data.audio = audio_task.join().ok()??;
        pack.runtime_files = file_task.join().ok()??;
        Some(pack)
    })
}

// The exporter represents Vec<u8> as a definite CBOR array of unsigned
// integers. Keep the general decoder for all other representations.
fn read_files(bytes: &[u8]) -> Option<BTreeMap<String, Vec<u8>>> {
    let mut cursor = Cursor { bytes, pos: 0 };
    let mut files = BTreeMap::new();
    for _ in 0..cursor.map_len()? {
        let (kind, len) = cursor.header()?;
        if kind != 3 {
            return None;
        }
        let name = std::str::from_utf8(cursor.take(len)?).ok()?;
        let data = cursor.byte_array()?;
        if files.insert(name.to_owned(), data).is_some() {
            return None;
        }
    }
    (cursor.pos == bytes.len()).then_some(files)
}

impl Cursor<'_> {
    fn byte_array(&mut self) -> Option<Vec<u8>> {
        let (kind, count) = self.header()?;
        if kind != 4 || count > self.bytes.len() - self.pos {
            return None;
        }
        let mut data = Vec::with_capacity(count);
        for _ in 0..count {
            let byte = match *self.bytes.get(self.pos)? {
                n @ 0..=23 => n,
                24 => {
                    self.pos += 1;
                    *self.bytes.get(self.pos)?
                }
                _ => return None,
            };
            self.pos += 1;
            data.push(byte);
        }
        Some(data)
    }
}

pub(super) fn read_file(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut cursor = Cursor { bytes, pos: 0 };
    let data = cursor.byte_array()?;
    (cursor.pos == bytes.len()).then_some(data)
}

#[cfg(test)]
mod tests {
    use super::read_file;

    #[test]
    fn byte_array_path_requires_one_complete_unsigned_array() {
        for invalid in [
            &[0x81, 24][..], // truncated integer
            &[0x81, 0x20], // negative number
            &[0x81, 0x19, 1, 0], // out of range
            &[0x80, 0], // trailing data
            &[0x82, 1], // insufficient elements
            &[0x40], // byte string
        ] {
            assert_eq!(read_file(invalid), None);
        }
    }
}
