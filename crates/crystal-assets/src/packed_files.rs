//! Buffered loading and optional indexed reads for native game clients.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result, ensure};
use crystal_core::multiplayer::{fnv1a32_bytes, fnv1a32_extend};
use crystal_core::save::SaveModpackIdentity;
use sha2::{Digest, Sha256};

use crate::{
    COMPILED_GAME_PACK_HEADER_LEN, CompiledGamePack, check_pack_hash, compiled_pack_header,
    decode_compiled_game_pack, decode_pack_payload, pack_load_trace, validate_compiled_game_pack_path,
    verify_compiled_game_pack_for_runtime,
};

const BLOCK: usize = 64 * 1024;
const FILES_KEY: &[u8] = b"mruntime_files"; // CBOR text of length 13.

#[derive(Debug)]
struct Entry {
    offset: u64,
    length: usize,
    hash: [u8; 32],
    original: [u8; 32],
    decoded: OnceLock<Vec<u8>>,
}

/// An open pack with verified byte ranges. Decoded files are shared by all
/// readers and live as long as their borrowed slices can be used.
#[derive(Debug)]
pub struct PackedFiles {
    file: Mutex<File>,
    entries: BTreeMap<String, Entry>,
}

/// Read and certify a game without keeping a second, encoded copy in memory.
/// The save digest covers the exact original frame, including its header.
/// When requested, index canonical presentation files for lazy access. Valid
/// packs with alternate CBOR encodings keep their decoded files instead.
///
/// Returns errors from opening, reading, decoding or verifying the pack.
pub fn open(
    path: &Path,
    index_files: bool,
) -> Result<(CompiledGamePack, SaveModpackIdentity, Option<PackedFiles>)> {
    validate_compiled_game_pack_path(path)?;
    let mut file = File::open(path).with_context(|| format!("read {}", path.display()))?;
    let (pack, digest, offset) = decode(&mut file, path, index_files)?;
    // Indexing compares the file against the decoded data. Run it alongside
    // the independent catalog checks, and only publish after both finish.
    let entries = std::thread::scope(|scope| -> Result<_> {
        let task = offset.and_then(|start| {
            let pack = &pack;
            let file = &mut file;
            std::thread::Builder::new()
                .spawn_scoped(scope, move || index(file, pack, start))
                .ok()
        });
        verify_compiled_game_pack_for_runtime(&pack)?;
        let _span = pack_load_trace::Span::new("pack.file_index_wait");
        Ok(task.and_then(|task| task.join().ok().flatten()))
    })?;
    let identity = SaveModpackIdentity::new(pack.runtime_modpack_id()?, digest)?;
    let files = entries.map(|entries| PackedFiles {
        file: Mutex::new(file),
        entries,
    });
    if index_files && files.is_none() {
        let _fallback = pack_load_trace::Span::new("pack.files_resident");
    }
    Ok((pack, identity, files))
}

// Hash below BufReader so the digest receives blocks even when decoding
// individual CBOR integers. The file can change between validation and use.
struct DigestReader<'a> {
    file: &'a mut File,
    hash: Sha256,
}

impl Read for DigestReader<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let count = self.file.read(bytes)?;
        self.hash.update(&bytes[..count]);
        Ok(count)
    }
}

fn decode(
    file: &mut File,
    path: &Path,
    index_files: bool,
) -> Result<(CompiledGamePack, String, Option<u64>)> {
    let len = usize::try_from(file.metadata()?.len())?;
    // A bounded snapshot gives decoding and the save digest identical
    // bytes without a second disk pass or a second full SHA-256. Keep
    // streaming for larger packs and memory-constrained machines.
    if (8 * 1024 * 1024..=128 * 1024 * 1024).contains(&len)
        && std::thread::available_parallelism().is_ok_and(|n| n.get() >= 4)
    {
        let mut bytes = Vec::new();
        if bytes.try_reserve_exact(len).is_ok() {
            bytes.resize(len, 0);
            file.read_exact(&mut bytes)?;
            let identify = || {
                let offset = index_files
                    .then(|| bytes.windows(FILES_KEY.len()).rposition(|w| w == FILES_KEY))
                    .flatten()
                    .map(|pos| (pos + FILES_KEY.len()) as u64);
                (format!("{:x}", Sha256::digest(&bytes)), offset)
            };
            return std::thread::scope(|scope| {
                let task = std::thread::Builder::new().spawn_scoped(scope, identify).ok();
                let pack = decode_compiled_game_pack(&bytes, path)?;
                let (digest, offset) = task
                    .and_then(|task| task.join().ok())
                    .unwrap_or_else(identify);
                Ok((pack, digest, offset))
            });
        }
    }
    let _trace = pack_load_trace::Span::new("pack.decode");
    let mut header = [0; COMPILED_GAME_PACK_HEADER_LEN];
    let header = &mut header[..len.min(COMPILED_GAME_PACK_HEADER_LEN)];
    file.read_exact(header)?;
    let expected = compiled_pack_header(header, len, path)?;
    let mut digest = Sha256::new();
    digest.update(&*header);
    let mut offset = None;
    {
        let _trace = pack_load_trace::Span::new("pack.frame_hash");
        let mut checksum = fnv1a32_bytes(&[]);
        let mut buffer = vec![0; BLOCK + FILES_KEY.len() - 1];
        let mut carry = 0;
        let mut pos = header.len();
        while pos < len {
            let count = (len - pos).min(BLOCK);
            let end = carry + count;
            let chunk = &mut buffer[carry..end];
            file.read_exact(chunk)?;
            checksum = fnv1a32_extend(checksum, chunk);
            digest.update(&*chunk);
            if index_files {
                // Preserve a partial key across block boundaries.
                if let Some(start) = buffer[..end]
                    .windows(FILES_KEY.len())
                    .rposition(|w| w == FILES_KEY)
                {
                    offset = Some((pos - carry + start + FILES_KEY.len()) as u64);
                }
                carry = end.min(FILES_KEY.len() - 1);
                buffer.copy_within(end - carry..end, 0);
            }
            pos += count;
        }
        check_pack_hash(path, checksum, expected)?;
    }
    let digest = digest.finalize();
    file.rewind()?;
    let source = DigestReader {
        file,
        hash: Sha256::new(),
    };
    let mut reader = BufReader::with_capacity(BLOCK, source);
    reader.read_exact(header)?;
    let pack = decode_pack_payload(&mut reader, len - header.len(), path)?;
    ensure!(
        reader.fill_buf()?.is_empty() && reader.into_inner().hash.finalize() == digest,
        "compiled game pack {} changed during loading",
        path.display()
    );
    Ok((pack, format!("{digest:x}"), offset))
}

// Match the canonical serialization against disk in blocks. Even a single
// very large asset needs no second encoded allocation while indexing.
struct Match<'a> {
    reader: BufReader<&'a mut File>,
    offset: u64,
    hash: Sha256,
}

impl Write for Match<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let actual = self.reader.fill_buf()?;
        let count = actual.len().min(bytes.len());
        if actual[..count] != bytes[..count] {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.hash.update(&bytes[..count]);
        self.reader.consume(count);
        self.offset += count as u64;
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn index(file: &mut File, pack: &CompiledGamePack, start: u64) -> Option<BTreeMap<String, Entry>> {
    let files = pack.runtime_files();
    if files.is_empty() {
        return None;
    }
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut cursor = BufWriter::new(Match {
        reader: BufReader::with_capacity(BLOCK, file),
        offset: start,
        hash: Sha256::new(),
    });
    crate::cbor_identity_hash::write_length(files.len(), 0xa0, &mut cursor).ok()?;
    let mut entries = BTreeMap::new();
    for (name, data) in files {
        ciborium::ser::into_writer(name, &mut cursor).ok()?;
        cursor.flush().ok()?;
        let offset = cursor.get_ref().offset;
        cursor.get_mut().hash = Sha256::new();
        crate::cbor_identity_hash::write_file(data, &mut cursor).ok()?;
        cursor.flush().ok()?;
        entries.insert(
            name.clone(),
            Entry {
                offset,
                length: usize::try_from(cursor.get_ref().offset - offset).ok()?,
                hash: cursor.get_mut().hash.finalize_reset().into(),
                original: Sha256::digest(data).into(),
                decoded: OnceLock::new(),
            },
        );
    }
    Some(entries)
}

impl PackedFiles {
    /// Move unchanged files to the index after regional patches. New or
    /// replaced files stay resident, and deleted files must stay deleted.
    pub fn retain_unchanged(&mut self, resident: &mut BTreeMap<String, Vec<u8>>) {
        self.entries.retain(|name, entry| {
            resident
                .get(name)
                .is_some_and(|bytes| <[u8; 32]>::from(Sha256::digest(bytes)) == entry.original)
        });
        resident.retain(|name, _| !self.contains(name));
    }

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
        let decoded = Self::decode_entry(&mut file, name, entry)?;
        Ok(Some(entry.decoded.get_or_init(|| decoded)))
    }

    /// Read a file without permanently caching its encoded image. Renderers
    /// that keep their own pixels can discard the source as soon as it decodes.
    /// Returns the same I/O and integrity errors as [Self::get].
    pub fn read_once(&self, name: &str) -> io::Result<Option<Cow<'_, [u8]>>> {
        let Some(entry) = self.entries.get(name) else {
            return Ok(None);
        };
        if let Some(bytes) = entry.decoded.get() {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        let mut file = self.file.lock().unwrap_or_else(|error| error.into_inner());
        Ok(Some(Cow::Owned(Self::decode_entry(&mut file, name, entry)?)))
    }

    fn decode_entry(file: &mut File, name: &str, entry: &Entry) -> io::Result<Vec<u8>> {
        let _trace = pack_load_trace::Span::new("pack.sync_asset_read");
        file.seek(SeekFrom::Start(entry.offset))?;
        let mut encoded = vec![0; entry.length];
        file.read_exact(&mut encoded)?;
        if <[u8; 32]>::from(Sha256::digest(&encoded)) != entry.hash {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("pack asset changed after verification: {name}"),
            ));
        }
        if let Some(data) = crate::parallel_pack::read_file(&encoded) {
            return Ok(data);
        }
        ciborium::from_reader(encoded.as_slice())
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))
    }
}
