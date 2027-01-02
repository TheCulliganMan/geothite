//! Content-addressed native geometry. A window is a small ordered list of
//! LZ4 blocks. Publish the list last, so interruption can only cost a miss.
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use sha2::{Digest, Sha256};

use super::{Level, MAGIC, blobs};

const BUDGET: u64 = 512 * 1024 * 1024;
const BLOCK: usize = 2 * 1024 * 1024;
const MAX_INDEX: u64 = 64 * 1024;
type Id = [u8; 32];

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn block_path(root: &Path, id: &Id) -> PathBuf {
    let digest = sha2::digest::Output::<Sha256>::from(*id);
    root.join(format!("{digest:x}.gblk"))
}

fn read_limited(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let size = file.metadata()?.len();
    if size > limit {
        return Err(invalid("oversized terrain cache entry"));
    }
    let mut data = Vec::with_capacity(size as usize);
    file.take(limit + 1).read_to_end(&mut data)?;
    if data.len() as u64 != size {
        return Err(invalid("truncated terrain cache entry"));
    }
    Ok(data)
}

fn index(path: &Path) -> io::Result<Vec<Id>> {
    let data = read_limited(path, MAX_INDEX)?;
    if data.len() < 72 || &data[..8] != MAGIC || (data.len() - 40) % 32 != 0 {
        return Err(invalid("invalid native level index"));
    }
    let name = path.file_stem().and_then(|s| s.to_str()).ok_or(invalid("missing key"))?;
    let checksum = Sha256::new().chain_update(name).chain_update(&data[40..]).finalize();
    if data[8..40] != checksum[..] {
        return Err(invalid("wrong or damaged native level index"));
    }
    Ok(data[40..].chunks_exact(32).map(|v| v.try_into().expect("digest width")).collect())
}

pub(super) struct Reader<'a> {
    root: &'a Path,
    ids: std::vec::IntoIter<Id>,
    buffer: Vec<u8>,
    offset: usize,
    pub(super) bytes: u64,
}

impl<'a> Reader<'a> {
    pub(super) fn open(level: &'a Level) -> io::Result<Self> {
        let ids = index(&level.file)?;
        Ok(Self {
            root: level.root(),
            bytes: (40 + 32 * ids.len()) as u64,
            ids: ids.into_iter(),
            buffer: Vec::new(),
            offset: 0,
        })
    }

    pub(super) fn complete(&self) -> bool {
        self.ids.len() == 0 && self.offset == self.buffer.len()
    }
}

impl Read for Reader<'_> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if output.is_empty() {
            return Ok(0);
        }
        if self.offset == self.buffer.len() {
            let Some(id) = self.ids.next() else {
                return Ok(0);
            };
            let compressed = read_limited(&block_path(self.root, &id), (BLOCK * 2) as u64)?;
            if compressed.len() < 5 || Sha256::digest(&compressed)[..] != id {
                return Err(invalid("damaged terrain block"));
            }
            let size = u32::from_le_bytes(compressed[..4].try_into().expect("block length")) as usize;
            if !(1..=BLOCK).contains(&size) {
                return Err(invalid("invalid terrain block size"));
            }
            self.buffer.resize(size, 0);
            let decoded = lz4_flex::decompress_into(&compressed[4..], &mut self.buffer)
                .map_err(io::Error::other)?;
            if decoded != size {
                return Err(invalid("truncated terrain block"));
            }
            self.bytes += compressed.len() as u64;
            self.offset = 0;
        }
        let n = output.len().min(self.buffer.len() - self.offset);
        output[..n].copy_from_slice(&self.buffer[self.offset..self.offset + n]);
        self.offset += n;
        Ok(n)
    }
}

#[derive(Default)]
struct Blocks {
    pending: Vec<u8>,
    ids: Vec<Id>,
    data: HashMap<Id, Vec<u8>>,
    bytes: u64,
}

impl Blocks {
    fn flush(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let compressed = lz4_flex::compress_prepend_size(&self.pending);
        self.pending.clear();
        let id = Sha256::digest(&compressed).into();
        self.ids.push(id);
        self.bytes += compressed.len() as u64;
        self.data.entry(id).or_insert(compressed);
    }

    fn append(&mut self, mut bytes: &[u8]) {
        // Align large mesh and height buffers independently of changes in
        // earlier material batches. Pack small buffers to avoid tiny files.
        if bytes.len() >= BLOCK / 2 {
            self.flush();
        }
        while !bytes.is_empty() {
            let n = bytes.len().min(BLOCK - self.pending.len());
            self.pending.extend_from_slice(&bytes[..n]);
            bytes = &bytes[n..];
            if self.pending.len() == BLOCK {
                self.flush();
            }
        }
    }
}

fn owned(path: &Path) -> bool {
    path.file_stem().and_then(|v| v.to_str()).is_some_and(|name| {
        name.len() == 64 && name.bytes().all(|b| b.is_ascii_hexdigit())
    })
}

// Account for each block once. Rebuild the reference set from the tiny
// indexes under the writer lock, including after an interrupted publication.
fn reserve(level: &Level, blocks: &Blocks, index_size: u64) -> io::Result<()> {
    let root = level.root();
    let mut remaining = BUDGET.checked_sub(index_size).ok_or(invalid("oversized index"))?;
    let mut keep = HashSet::new();
    for (id, data) in &blocks.data {
        remaining = remaining.checked_sub(data.len() as u64).ok_or(invalid("oversized level"))?;
        keep.insert(block_path(root, id));
    }

    let mut windows = Vec::new();
    let mut sizes = HashMap::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if !owned(&path) || !entry.file_type()?.is_file() {
            continue;
        }
        let meta = entry.metadata()?;
        match path.extension().and_then(|v| v.to_str()) {
            Some("glev") if path != level.file => {
                windows.push((meta.modified()?, path, meta.len()));
            }
            Some("gblk") => {
                sizes.insert(path, meta.len());
            }
            _ => {}
        }
    }
    windows.sort_unstable_by_key(|w| std::cmp::Reverse(w.0));
    for (_, path, size) in windows {
        let ids = match index(&path) {
            Ok(ids) => ids,
            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                fs::remove_file(path)?;
                continue;
            }
            Err(error) => return Err(error),
        };
        let needed: HashSet<_> = ids.iter().map(|id| block_path(root, id))
            .filter(|path| !keep.contains(path)).collect();
        let cost = needed.iter().try_fold(size, |sum, path| sum.checked_add(*sizes.get(path)?));
        if let Some(cost) = cost.filter(|&n| n <= remaining) {
            remaining -= cost;
            keep.extend(needed);
        } else {
            fs::remove_file(path)?;
        }
    }
    for path in sizes.keys().filter(|path| !keep.contains(*path)) {
        fs::remove_file(path)?;
    }
    Ok(())
}

fn publish(temp: &Path, path: &Path, data: &[u8]) -> io::Result<()> {
    let mut file = File::create_new(temp)?;
    file.write_all(data)?;
    drop(file);
    fs::rename(temp, path)
}

pub(super) fn save(
    level: &Level,
    header: &[u8],
    pages: blobs::PageSession,
) -> io::Result<u64> {
    let mut blocks = Blocks::default();
    blocks.append(&(header.len() as u32).to_le_bytes());
    blocks.append(header);
    blocks.flush();
    pages.drain_native(|buffer| {
        blocks.append(buffer);
        Ok(())
    })?;
    blocks.flush();
    let mut data = MAGIC.to_vec();
    let ids = blocks.ids.as_flattened();
    let name = level.file.file_stem().and_then(|s| s.to_str()).ok_or(invalid("missing key"))?;
    data.extend_from_slice(&Sha256::new().chain_update(name).chain_update(ids).finalize());
    data.extend_from_slice(ids);
    if data.len() as u64 > MAX_INDEX {
        return Err(invalid("oversized native level index"));
    }

    let root = level.root();
    fs::create_dir_all(root)?;
    let lock = File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(root.join(".terrain.lock"))?;
    lock.try_lock().map_err(io::Error::other)?;
    let tmp = root.join(".terrain.pending");
    if tmp.is_file() {
        fs::remove_file(&tmp)?;
    }
    if level.local {
        reserve(level, &blocks, data.len() as u64)?;
    }
    let result = (|| {
        for (id, block) in blocks.data {
            let path = block_path(root, &id);
            if !read_limited(&path, block.len() as u64).is_ok_and(|old| old == block) {
                publish(&tmp, &path, &block)?;
            }
        }
        publish(&tmp, &level.file, &data)?;
        Ok(blocks.bytes + data.len() as u64)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

pub(super) fn touch(path: &Path) {
    if let Ok(file) = File::options().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_windows_share_buffers_and_repair_damaged_blocks() {
        let id = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("geothite-test-{}-{id}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let level = |n: usize| Level {
            file: root.join(format!("{n:064x}.glev")),
            local: true,
            bindings: Default::default(),
        };
        let values: blobs::Bulk<u32> = (0..600_000).collect();
        let save_window = |n: usize| {
            let (header, pages) = blobs::encode_header(0, &(n, &values)).unwrap();
            save(&level(n), &header, pages).unwrap();
            index(&level(n).file).unwrap()
        };
        let summer = save_window(1);
        let winter = save_window(2);
        assert_ne!(summer[0], winter[0]);
        assert_eq!(&summer[1..], &winter[1..]);
        let window = level(1);
        let read = || -> io::Result<Vec<u32>> {
            let mut input = Reader::open(&window)?;
            let mut len = [0; 4];
            input.read_exact(&mut len)?;
            let mut header = vec![0; u32::from_le_bytes(len) as usize];
            input.read_exact(&mut header)?;
            let ((n, mut bulk), mut store) =
                blobs::decode_header::<(usize, blobs::Bulk<u32>)>(0, &header).unwrap();
            assert_eq!(n, 1);
            store.read_from(&mut input)?;
            assert!(input.complete());
            assert!(bulk.resolve(&mut store).unwrap());
            Ok(bulk.into_vec().unwrap())
        };
        assert_eq!(read().unwrap(), values.as_slice().unwrap());
        fs::write(block_path(&root, &summer[1]), b"broken").unwrap();
        assert_eq!(read().unwrap_err().kind(), io::ErrorKind::InvalidData);
        save_window(2);
        assert_eq!(read().unwrap(), values.as_slice().unwrap());
        fs::remove_dir_all(root).unwrap();
    }
}
