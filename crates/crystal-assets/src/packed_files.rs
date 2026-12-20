//! Indexed reads from the verified CBOR runtime file map in a desktop pack.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use anyhow::Result;
use sha2::{Digest, Sha256};

use crate::{LoadedCompiledGamePack, load_verified_compiled_game_pack_bytes, pack_load_trace};

#[derive(Debug)]
struct Entry {
    offset: u64,
    length: usize,
    hash: [u8; 32],
    decoded: OnceLock<Vec<u8>>,
}

/// An open pack with verified byte ranges. Decoded files are shared by all
/// readers and live as long as their borrowed slices can be used.
#[derive(Debug)]
pub struct PackedFiles {
    file: Mutex<File>,
    entries: BTreeMap<String, Entry>,
}

/// Read and certify the complete pack once. The optional index describes only
/// its presentation files. Valid packs with alternate CBOR encodings retain
/// their decoded files instead.
///
/// Returns errors from opening, reading, decoding or verifying the pack.
pub fn open(path: &Path) -> Result<(LoadedCompiledGamePack, Option<PackedFiles>)> {
    let mut file = File::open(path)?;
    let mut bytes = Vec::with_capacity(usize::try_from(file.metadata()?.len())?);
    file.read_to_end(&mut bytes)?;
    let loaded = load_verified_compiled_game_pack_bytes(path, bytes)?;
    let _span = pack_load_trace::Span::new("pack.file_index");
    let files = index(&loaded).map(|entries| PackedFiles {
        file: Mutex::new(file),
        entries,
    });
    if files.is_none() {
        let _fallback = pack_load_trace::Span::new("pack.files_resident");
    }
    Ok((loaded, files))
}

// Compare the canonical serialization directly with the verified archive.
// This avoids a second copy of large files and rejects ambiguous offsets.
struct Match<'a>(&'a [u8]);

impl Write for Match<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 = self.0.strip_prefix(bytes).ok_or(io::ErrorKind::InvalidData)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn index(loaded: &LoadedCompiledGamePack) -> Option<BTreeMap<String, Entry>> {
    let files = loaded.pack().runtime_files();
    if files.is_empty() {
        return None;
    }
    let archive = loaded.bytes();
    let key = b"mruntime_files"; // CBOR text of length 13.
    let start = archive.windows(key.len()).rposition(|w| w == key)? + key.len();
    let header = match *archive.get(start)? {
        0xa0..=0xb7 => 1,
        0xb8 => 2,
        0xb9 => 3,
        0xba => 5,
        0xbb => 9,
        _ => return None,
    };
    let mut cursor = Match(archive.get(start + header..)?);
    let mut entries = BTreeMap::new();
    for (name, data) in files {
        ciborium::ser::into_writer(name, &mut cursor).ok()?;
        let offset = archive.len() - cursor.0.len();
        ciborium::ser::into_writer(data, &mut cursor).ok()?;
        let end = archive.len() - cursor.0.len();
        entries.insert(
            name.clone(),
            Entry {
                offset: offset as u64,
                length: end - offset,
                hash: Sha256::digest(&archive[offset..end]).into(),
                decoded: OnceLock::new(),
            },
        );
    }
    Some(entries)
}

impl PackedFiles {
    /// Return verified keys without reading the corresponding data.
    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.entries.keys()
    }

    /// Check the index without performing any file I/O.
    pub fn contains(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }

    /// Decode an individual asset on first use. A missing key returns None.
    /// Returns an I/O error on short reads, changed content or invalid CBOR.
    pub fn get(&self, name: &str) -> io::Result<Option<&[u8]>> {
        let Some(entry) = self.entries.get(name) else {
            return Ok(None);
        };
        if let Some(bytes) = entry.decoded.get() {
            return Ok(Some(bytes));
        }
        let mut file = self.file.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(bytes) = entry.decoded.get() {
            return Ok(Some(bytes));
        }
        file.seek(SeekFrom::Start(entry.offset))?;
        let mut encoded = vec![0; entry.length];
        file.read_exact(&mut encoded)?;
        if <[u8; 32]>::from(Sha256::digest(&encoded)) != entry.hash {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("pack asset changed after verification: {name}"),
            ));
        }
        let decoded = ciborium::from_reader(encoded.as_slice())
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
        Ok(Some(entry.decoded.get_or_init(|| decoded)))
    }
}
