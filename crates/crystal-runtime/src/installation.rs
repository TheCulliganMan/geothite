//! Authenticated section directory for installed native content.
//! The root digest comes from the installer, never from the data file.
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use anyhow::{Context, Result, ensure};
use crystal_assets::{AssetRoot, GameDataSet, packed_files};
use flatbuffers::{FlatBufferBuilder, ForwardsUOffset, Vector};
use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

use super::{CrystalRuntime, GameViewport, RuntimeAssetMountCache, RuntimeAudioCatalog};

#[path = "installed_audio.rs"]
mod installed_audio;

const FORMAT: &[u8; 8] = b"GEO3D002";
const ENGINE: &str = concat!("geothite/", env!("CARGO_PKG_VERSION"), "/native-2");
const ALIGN: u64 = 256;
const MAX_INDEX: u64 = 32 << 20;
const ENTRY: usize = 48;

#[derive(Debug)]
struct Section {
    offset: u64,
    size: u64,
    hash: [u8; 32],
    #[cfg(windows)]
    checked: OnceLock<()>,
    #[cfg(not(windows))]
    bytes: OnceLock<Vec<u8>>,
}

#[derive(Debug)]
pub(crate) struct Installation {
    #[cfg(windows)]
    mapping: memmap2::Mmap,
    _file: File,
    sections: BTreeMap<String, Section>,
}

struct Compiler {
    file: File,
    entries: BTreeMap<String, (u64, u64, [u8; 32])>,
}

impl Compiler {
    fn write(&mut self, name: String, bytes: &[u8]) -> Result<()> {
        let pos = self.file.stream_position()?.next_multiple_of(ALIGN);
        self.file.seek(SeekFrom::Start(pos))?;
        self.file.write_all(bytes)?;
        let item = (pos, bytes.len() as u64, Sha256::digest(bytes).into());
        ensure!(
            self.entries.insert(name, item).is_none(),
            "duplicate section"
        );
        Ok(())
    }

    fn encode(&mut self, name: &str, value: &impl Serialize) -> Result<()> {
        let mut bytes = Vec::new();
        ciborium::into_writer(value, &mut bytes)?;
        self.write(name.into(), &bytes)
    }

    fn finish(mut self) -> Result<String> {
        // FlatBuffers vector of sorted UTF-8 keys. The parallel fixed-width
        // extent table allows independent, authenticated payload reads.
        let mut builder = FlatBufferBuilder::new();
        let names: Vec<_> = self
            .entries
            .keys()
            .map(|key| builder.create_string(key))
            .collect();
        let root = builder.create_vector(&names);
        builder.finish(root, None);
        let keys = builder.finished_data();
        let mut directory = FORMAT.to_vec();
        directory.extend_from_slice(ENGINE.as_bytes());
        directory.extend_from_slice(&(keys.len() as u64).to_le_bytes());
        directory.extend_from_slice(keys);
        for (offset, len, hash) in self.entries.values() {
            directory.extend_from_slice(&offset.to_le_bytes());
            directory.extend_from_slice(&len.to_le_bytes());
            directory.extend_from_slice(hash);
        }
        ensure!(
            directory.len() as u64 <= MAX_INDEX,
            "native directory too large"
        );
        self.file.write_all(&directory)?;
        self.file
            .write_all(&(directory.len() as u64).to_le_bytes())?;
        self.file.sync_all()?;
        Ok(format!("{:x}", Sha256::digest(directory)))
    }
}

/// Verify an external pack and compile its patched native runtime sections.
/// Returns the root digest for trusted installation configuration.
/// Fails on invalid source content, an existing output, or I/O errors.
pub fn compile_native(
    source: &Path,
    output: &Path,
    bake: impl FnOnce(
        &CrystalRuntime,
        &[Arc<super::RuntimeMapCatalogSnapshot>],
        &[super::RuntimeTilesetCatalogSnapshot],
        &mut dyn FnMut(String, &[u8]) -> Result<()>,
    ) -> Result<()>,
) -> Result<String> {
    let (pack, identity, _) = packed_files::open(source, false)?;
    let root = AssetRoot::new(source.parent().context("pack directory")?.to_owned());
    let runtime = CrystalRuntime::prepare_verified_pack(&root, pack, identity, |files| {
        crystal_assets::validate_compiled_runtime_files(files)?;
        Ok(())
    })?;
    let mut writer = Compiler {
        file: File::create_new(output)?,
        entries: BTreeMap::new(),
    };
    let result = (|| {
        bake(
            &runtime,
            &runtime.map_catalog,
            &runtime.tileset_catalog_snapshot(),
            &mut |key, bytes| writer.write(format!("terrain/{key}"), bytes),
        )?;
        let mut data =
            Arc::try_unwrap(runtime.data).map_err(|_| anyhow::anyhow!("shared import data"))?;
        writer.encode("identity", &(runtime.modpack, runtime.pack_identity))?;
        writer.encode("portraits", &runtime.trainer_portraits)?;
        writer.encode("audio", runtime.audio.as_ref())?;
        let assets = std::mem::take(&mut data.audio);
        let bindings = installed_audio::bind(assets.clone(), &runtime.audio);
        writer.encode("audio-bindings", &bindings)?;
        ensure!(
            installed_audio::restore(bindings, &runtime.audio)? == assets,
            "native audio bindings changed authored data"
        );
        drop(assets);
        for (key, map) in std::mem::take(&mut data.maps) {
            writer.encode(&format!("map/{key}"), &map)?;
        }
        writer.encode("scripts", &std::mem::take(&mut data.map_scripts))?;
        writer.encode("catalog", &data)?;
        for (key, bytes) in runtime.runtime_files.iter() {
            writer.write(format!("file/{key}"), bytes)?;
        }
        writer.finish()
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(output);
    }
    result
}

fn number(bytes: &[u8]) -> Result<u64> {
    Ok(u64::from_le_bytes(bytes.try_into()?))
}

impl CrystalRuntime {
    /// Borrow a verified native terrain record. External packs and changed
    /// placements can have no matching record. Integrity failures return errors.
    pub fn terrain_record(&self, key: &str) -> io::Result<Option<&[u8]>> {
        let Some(store) = &self.runtime_asset_mount.installation else {
            return Ok(None);
        };
        store
            .sections
            .get(&format!("terrain/{key}"))
            .map(|s| store.bytes(s))
            .transpose()
    }
}

impl Installation {
    pub(super) fn open(path: &Path, digest: &str) -> Result<Self> {
        let mut options = File::options();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(1); // FILE_SHARE_READ only
        }
        let mut file = options.open(path)?;
        let end = file.seek(SeekFrom::End(-8))?;
        let mut size = [0; 8];
        file.read_exact(&mut size)?;
        let size = number(&size)?;
        ensure!(size <= MAX_INDEX && size <= end, "invalid directory size");
        let start = end - size;
        file.seek(SeekFrom::Start(start))?;
        let mut directory = vec![0; size as usize];
        file.read_exact(&mut directory)?;
        ensure!(
            format!("{:x}", Sha256::digest(&directory)) == digest,
            "native installation root mismatch"
        );
        let mut input = directory.as_slice();
        input = input
            .strip_prefix(FORMAT)
            .and_then(|v| v.strip_prefix(ENGINE.as_bytes()))
            .context("incompatible native installation")?;
        let mut length = [0; 8];
        input.read_exact(&mut length)?;
        let key_len = usize::try_from(number(&length)?)?;
        let (keys, entries) = input
            .split_at_checked(key_len)
            .context("invalid key extent")?;
        let names = flatbuffers::root::<Vector<'_, ForwardsUOffset<&str>>>(keys)?;
        ensure!(entries.len() == names.len() * ENTRY, "invalid extent count");
        let mut sections = BTreeMap::new();
        for (name, entry) in names.iter().zip(entries.chunks_exact(ENTRY)) {
            let offset = number(&entry[..8])?;
            let size = number(&entry[8..16])?;
            ensure!(
                offset % ALIGN == 0 && offset <= start && size <= start - offset,
                "invalid section"
            );
            let record = Section {
                offset,
                size,
                hash: entry[16..].try_into()?,
                #[cfg(windows)]
                checked: OnceLock::new(),
                #[cfg(not(windows))]
                bytes: OnceLock::new(),
            };
            ensure!(
                sections.insert(name.to_owned(), record).is_none(),
                "duplicate section"
            );
        }
        Ok(Self {
            #[cfg(windows)]
            // SAFETY: The retained Windows descriptor denies concurrent
            // writers and deletion for the full mapping lifetime.
            mapping: unsafe { memmap2::Mmap::map(&file)? },
            _file: file,
            sections,
        })
    }

    fn bytes(&self, section: &Section) -> io::Result<&[u8]> {
        let verify = |bytes: &[u8]| -> io::Result<()> {
            if <[u8; 32]>::from(Sha256::digest(bytes)) != section.hash {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "native section hash mismatch",
                ));
            }
            Ok(())
        };
        #[cfg(windows)]
        {
            let bytes =
                &self.mapping[section.offset as usize..(section.offset + section.size) as usize];
            if section.checked.get().is_none() {
                verify(bytes)?;
                let _ = section.checked.set(());
            }
            Ok(bytes)
        }
        #[cfg(unix)]
        {
            // A loose Unix descriptor cannot exclude writers. Verify a
            // private snapshot before publishing any borrowed data.
            use std::os::unix::fs::FileExt;
            if let Some(bytes) = section.bytes.get() {
                return Ok(bytes);
            }
            let mut bytes = vec![0; section.size as usize];
            self._file.read_exact_at(&mut bytes, section.offset)?;
            verify(&bytes)?;
            Ok(section.bytes.get_or_init(|| bytes))
        }
    }

    pub(super) fn get(&self, key: &str) -> io::Result<Option<&[u8]>> {
        self.sections
            .get(&format!("file/{key}"))
            .map(|s| self.bytes(s))
            .transpose()
    }

    pub(super) fn contains(&self, key: &str) -> bool {
        self.sections.contains_key(&format!("file/{key}"))
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &str> {
        self.sections.keys().filter_map(|k| k.strip_prefix("file/"))
    }

    fn decode<T: DeserializeOwned>(&self, key: &str) -> Result<T> {
        let entry = self
            .sections
            .get(key)
            .with_context(|| format!("missing section {key}"))?;
        ciborium::from_reader(self.bytes(entry)?).with_context(|| format!("decode section {key}"))
    }

    pub(super) fn runtime(self) -> Result<CrystalRuntime> {
        let (modpack, pack_identity) = self.decode("identity")?;
        let trainer_portraits = self.decode("portraits")?;
        let keys: Vec<_> = self
            .sections
            .keys()
            .filter(|k| k.starts_with("map/"))
            .collect();
        let (catalog, scripts, audio, maps) = std::thread::scope(|scope| -> Result<_> {
            let audio = scope.spawn(|| self.decode::<RuntimeAudioCatalog>("audio"));
            let catalog = scope.spawn(|| self.decode::<GameDataSet>("catalog"));
            let scripts = scope.spawn(|| self.decode("scripts"));
            let workers = std::thread::available_parallelism()
                .map_or(1, usize::from)
                .min(8);
            let jobs: Vec<_> = keys
                .chunks(keys.len().div_ceil(workers).max(1))
                .map(|chunk| {
                    let store = &self;
                    scope.spawn(move || {
                        chunk
                            .iter()
                            .map(|key| Ok((key[4..].to_owned(), store.decode(key)?)))
                            .collect::<Result<Vec<_>>>()
                    })
                })
                .collect();
            let mut maps = BTreeMap::<String, crystal_assets::MapModule>::new();
            for job in jobs {
                maps.extend(
                    job.join()
                        .map_err(|_| anyhow::anyhow!("map worker failed"))??,
                );
            }
            Ok((
                catalog
                    .join()
                    .map_err(|_| anyhow::anyhow!("catalog worker failed"))??,
                scripts
                    .join()
                    .map_err(|_| anyhow::anyhow!("script worker failed"))??,
                audio
                    .join()
                    .map_err(|_| anyhow::anyhow!("audio worker failed"))??,
                maps,
            ))
        })?;
        drop(keys);
        let mut data = catalog;
        data.audio = installed_audio::restore(self.decode("audio-bindings")?, &audio)?;
        data.maps = maps;
        data.map_scripts = scripts;
        let map_catalog = CrystalRuntime::base_map_catalog_snapshot(&data);
        Ok(CrystalRuntime {
            modpack,
            pack_identity,
            data: Arc::new(data),
            audio: Arc::new(audio),
            runtime_files: Arc::default(),
            trainer_portraits,
            map_catalog,
            runtime_asset_mount: Arc::new(RuntimeAssetMountCache {
                installation: Some(self),
                ..Default::default()
            }),
            viewport: GameViewport::default(),
            catalog_cache: Arc::default(),
        })
    }
}
