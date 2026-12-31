//! Hash the canonical identity serialization without retaining another pack.
use anyhow::{Context, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{self, BufWriter, Write};

struct HashWriter(Sha256);
impl Write for HashWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// CBOR arrays of u8 are encoded as individual unsigned integers, not a
// byte string. Batch the same major-type-zero encodings for large assets.
// The index matcher and identity writer must agree on these exact bytes.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn write_file(bytes: &[u8], out: &mut impl Write) -> Result<()> {
    write_length(bytes.len(), 0x80, out)?;
    let mut block = [0u8; 8192];
    for chunk in bytes.chunks(block.len() / 2) {
        let mut used = 0;
        for &byte in chunk {
            if byte >= 24 {
                block[used] = 24;
                used += 1;
            }
            block[used] = byte;
            used += 1;
        }
        out.write_all(&block[..used])?;
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn write_length(len: usize, major: u8, out: &mut impl Write) -> Result<()> {
    let mut header = [0u8; 9];
    let size = {
        let mut remaining = header.as_mut_slice();
        ciborium::into_writer(&len, &mut remaining).context("encode CBOR collection length")?;
        9 - remaining.len()
    };
    header[0] |= major;
    out.write_all(&header[..size])?;
    Ok(())
}

pub(super) fn pack_hash(
    version: u16,
    data: &impl Serialize,
    manifest: &impl Serialize,
    files: &BTreeMap<String, Vec<u8>>,
    report: &impl Serialize,
) -> Result<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let size = files.values().map(Vec::len).sum::<usize>();
        if (1024 * 1024..=16 * 1024 * 1024).contains(&size)
            && std::thread::available_parallelism().is_ok_and(|n| n.get() >= 4)
        {
            return std::thread::scope(|scope| {
                let worker = std::thread::Builder::new().spawn_scoped(scope, || -> Result<_> {
                    let mut bytes = Vec::with_capacity(size * 2);
                    write_length(files.len(), 0xa0, &mut bytes)?;
                    for (name, file) in files {
                        ciborium::into_writer(name, &mut bytes).context("encode asset name")?;
                        write_file(file, &mut bytes)?;
                    }
                    Ok(bytes)
                });
                let Ok(worker) = worker else {
                    return hash(&(version, data, manifest, files, report));
                };
                // Keep a single SHA-256 stream in canonical five-tuple order.
                let mut writer = BufWriter::with_capacity(16 * 1024, HashWriter(Sha256::new()));
                write_length(5, 0x80, &mut writer)?;
                ciborium::into_writer(&version, &mut writer).context("encode pack version")?;
                ciborium::into_writer(data, &mut writer).context("encode game data")?;
                ciborium::into_writer(manifest, &mut writer).context("encode audio manifest")?;
                let files = worker.join().ok().context("asset encoding worker failed")??;
                writer.write_all(&files)?;
                ciborium::into_writer(report, &mut writer).context("encode pack report")?;
                writer.flush()?;
                Ok(format!("{:x}", writer.get_mut().0.finalize_reset()))
            });
        }
    }
    hash(&(version, data, manifest, files, report))
}

fn hash(value: &impl Serialize) -> Result<String> {
    let mut digest = HashWriter(Sha256::new());
    {
        // CBOR emits small headers and integer writes. Batch those updates in
        // fixed storage rather than hashing each byte or retaining the pack.
        let mut writer = BufWriter::with_capacity(16 * 1024, &mut digest);
        ciborium::into_writer(value, &mut writer).context("encode compiled game pack identity")?;
        writer
            .flush()
            .context("encode compiled game pack identity")?;
    }
    Ok(digest
        .0
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn native_asset_encoding_preserves_file_bytes_and_pack_identity() {
        let mut files = BTreeMap::new();
        for len in [0, 1, 23, 24, 255, 256, 4097, 65535, 65536, 1024 * 1024] {
            let file: Vec<u8> = (0..len).map(|i| i as u8).collect();
            let mut expected = Vec::new();
            ciborium::into_writer(&file, &mut expected).expect("reference file encoding");
            let mut actual = Vec::new();
            write_file(&file, &mut actual).expect("native file encoding");
            assert_eq!(actual, expected);
            assert_eq!(crate::parallel_pack::read_file(&actual).as_ref(), Some(&file));
            files.insert(format!("art/{len}"), file);
        }
        let data = ["grass", "water"];
        let manifest = [12_u32, 24];
        let report = "Pokémon";
        let expected = hash(&(7_u16, data, manifest, &files, report)).expect("reference identity");
        let actual = pack_hash(7, &data, &manifest, &files, &report).expect("native identity");
        assert_eq!(actual, expected);
    }

    #[test]
    fn streamed_identity_matches_buffered_cbor_for_nested_and_large_payloads() {
        let files = BTreeMap::from([
            ("empty", Vec::new()),
            (
                "artwork",
                (0..4 * 1024 * 1024).map(|i| (i % 251) as u8).collect(),
            ),
        ]);
        let value = (
            7_u16,
            files,
            [0.0_f32, -0.0, f32::INFINITY],
            "Unicode Pokémon",
        );
        let mut encoded = Vec::new();
        ciborium::into_writer(&value, &mut encoded).unwrap();
        let expected: String = Sha256::digest(&encoded)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(hash(&value).unwrap(), expected);
    }
}
