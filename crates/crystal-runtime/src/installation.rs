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

const FORMAT: &[u8; 8] = b"GEO3D007";
const ENGINE: &str = concat!("geothite/", env!("CARGO_PKG_VERSION"), "/native-7");
const ALIGN: u64 = 256;
const MAX_INDEX: u64 = 32 << 20;
const ENTRY: usize = 48;
const MUSIC_SECTIONS: usize = 4;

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

// The external pack has already passed command validation. Store the
// high-volume typed indices in field order, with no repeated JSON keys.
// This encoding is private to the versioned, authenticated installation.
fn take_indices(map: &mut crystal_assets::MapModule) -> Result<Vec<u8>> {
    let indices = (
        std::mem::take(&mut map.script_text_bodies),
        std::mem::take(&mut map.script_text_commands),
        std::mem::take(&mut map.script_control_commands),
        std::mem::take(&mut map.map_event_section_commands),
        std::mem::take(&mut map.objects),
        std::mem::take(&mut map.script_flag_commands),
        std::mem::take(&mut map.script_object_commands),
        std::mem::take(&mut map.blocks),
    );
    encode_indices(indices)
}

fn encode_indices<T: bincode::Encode + bincode::Decode<()> + Eq>(indices: T) -> Result<Vec<u8>> {
    let bytes = bincode::encode_to_vec(&indices, bincode::config::standard())?;
    let (decoded, used): (T, _) = bincode::decode_from_slice(&bytes, bincode::config::standard())?;
    ensure!(indices == decoded && used == bytes.len(), "map index mismatch");
    Ok(bytes)
}

fn restore_indices(map: &mut crystal_assets::MapModule, bytes: &[u8]) -> Result<()> {
    let (indices, used) = bincode::decode_from_slice(bytes, bincode::config::standard())?;
    ensure!(used == bytes.len(), "trailing map index data");
    (
        map.script_text_bodies,
        map.script_text_commands,
        map.script_control_commands,
        map.map_event_section_commands,
        map.objects,
        map.script_flag_commands,
        map.script_object_commands,
        map.blocks,
    ) = indices;
    Ok(())
}

type Definitions = BTreeMap<String, serde_json::Value>;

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
        // The installed catalog uses slice decoding. A byte-at-a-time
        // reader spends most startup time dispatching primitive values.
        let bytes = serde_json::to_vec(value).with_context(|| format!("encode {name}"))?;
        self.write(name.into(), &bytes)
    }

    fn split_map<T: Serialize>(&mut self, name: &str, mut entries: BTreeMap<String, T>) -> Result<()> {
        let tail = entries.keys().nth(entries.len() / 2).cloned()
            .map(|key| entries.split_off(&key))
            .unwrap_or_default();
        self.encode(name, &entries)?;
        self.encode(&format!("{name}/tail"), &tail)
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
    let runtime = runtime.compact_for_play();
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
        let assets = std::mem::take(&mut data.audio);
        let bindings = installed_audio::bind(assets.clone(), &runtime.audio);
        writer.encode("audio-bindings", &bindings)?;
        ensure!(
            installed_audio::restore(bindings, &runtime.audio)? == assets,
            "native audio bindings changed authored data"
        );
        drop(assets);
        let mut audio = Arc::try_unwrap(runtime.audio)
            .map_err(|_| anyhow::anyhow!("shared import audio"))?;
        // Distribute complete playback records without changing IDs,
        // programs, order within each record, or any playback metadata.
        let mut music: [BTreeMap<_, _>; MUSIC_SECTIONS] = std::array::from_fn(|_| BTreeMap::new());
        for (index, (id, program)) in std::mem::take(&mut audio.music).into_iter().enumerate() {
            music[index % MUSIC_SECTIONS].insert(id, program);
        }
        for (index, programs) in music.iter().enumerate() {
            writer.encode(&format!("music/{index}"), programs)?;
        }
        writer.encode("cries", &std::mem::take(&mut audio.cries))?;
        writer.encode("audio", &audio)?;
        for (key, mut map) in std::mem::take(&mut data.maps) {
            writer.write(format!("code/{key}"), std::mem::take(&mut map.scripts).native_bytes()?.as_slice())?;
            writer.write(format!("indices/{key}"), &take_indices(&mut map)?)?;
            writer.encode(&format!("map/{key}"), &map)?;
        }
        writer.split_map("scripts", std::mem::take(&mut data.map_scripts))?;
        if let Some(bank) = data.global_scripts.as_mut() {
            let indices = encode_indices((
                std::mem::take(&mut bank.script_text_bodies),
                std::mem::take(&mut bank.script_text_commands),
                std::mem::take(&mut bank.script_control_commands),
                std::mem::take(&mut bank.script_flag_commands),
                std::mem::take(&mut bank.script_object_commands),
            ))?;
            writer.write("global-indices".into(), &indices)?;
            writer.split_map("definitions", std::mem::take(&mut bank.definitions))?;
            writer.write("global-code".into(), &std::mem::take(&mut bank.scripts).native_bytes()?)?;
        }
        writer.encode("global", &data.global_scripts.take())?;
        writer.encode("animation", &std::mem::take(&mut data.battle_animations))?;
        writer.split_map("characters", std::mem::take(&mut data.npcs))?;
        writer.split_map("tilesets", std::mem::take(&mut data.tilesets))?;
        let mut story = std::mem::take(&mut data.story_events);
        let rest = story.split_off(story.len() / 2);
        writer.encode("story", &story)?;
        writer.encode("story/tail", &rest)?;
        let phases: Vec<_> = data.runtime_title_screen.program.subprograms.iter_mut()
            .map(|program| std::mem::take(&mut program.phases))
            .collect();
        writer.encode("title-phases", &phases)?;
        writer.encode("trainer", &(std::mem::take(&mut data.trainers),))?;
        writer.encode("species", &(std::mem::take(&mut data.pokemon), std::mem::take(&mut data.pokemon_frontpic_anim), std::mem::take(&mut data.pokedex_entries), std::mem::take(&mut data.learnsets), std::mem::take(&mut data.level_up_moves),))?;
        writer.encode("world", &(std::mem::take(&mut data.map_attributes), std::mem::take(&mut data.map_blocks), std::mem::take(&mut data.runtime_map_metadata), std::mem::take(&mut data.wild_encounters), std::mem::take(&mut data.field_encounters),))?;
        writer.encode("titles", &(std::mem::take(&mut data.runtime_title_screen), std::mem::take(&mut data.battle_anim_bundle), std::mem::take(&mut data.sprite_anim_bundle),))?;
        writer.encode("events", &(std::mem::take(&mut data.story_event_script_constants), std::mem::take(&mut data.asm_text), std::mem::take(&mut data.phone_scripts),))?;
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
        let mut records = Vec::with_capacity(names.len());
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
            records.push((name.to_owned(), record));
        }
        let sections: BTreeMap<_, _> = records.into_iter().collect();
        ensure!(sections.len() == names.len(), "duplicate section");
        Ok(Self {
            #[cfg(windows)]
            // SAFETY: The retained Windows descriptor denies concurrent
            // writers and deletion for the full mapping lifetime.
            mapping: unsafe { memmap2::Mmap::map(&file)? },
            _file: file,
            sections,
        })
    }

    fn bytes<'a>(&'a self, section: &'a Section) -> io::Result<&'a [u8]> {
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

    fn required(&self, key: &str) -> Result<&[u8]> {
        let entry = self
            .sections
            .get(key)
            .with_context(|| format!("missing section {key}"))?;
        Ok(self.bytes(entry)?)
    }

    fn decode<T: DeserializeOwned>(&self, key: &str) -> Result<T> {
        serde_json::from_slice(self.required(key)?).with_context(|| format!("decode section {key}"))
    }

    fn code(&self, name: &str) -> Result<crystal_assets::MapScripts> {
        crystal_assets::MapScripts::from_native_bytes(self.required(name)?)
    }

    pub(super) fn runtime(self) -> Result<CrystalRuntime> {
        let start = std::time::Instant::now();
        let profile = std::env::var_os("GEOTHITE_INIT_TIMING").is_some();
        let mark = |stage: &str| {
            if profile {
                eprintln!("native {stage} ready at {:.2} ms", start.elapsed().as_secs_f64() * 1000.);
            }
        };
        let (modpack, pack_identity) = self.decode("identity")?;
        let trainer_portraits = self.decode("portraits")?;
        let mut keys: Vec<_> = self.sections.iter()
            .filter(|(name, _)| name.starts_with("map/"))
            .map(|(name, section)| (name, section.size))
            .collect();
        // Scheduling the largest maps first keeps a single dense town
        // from extending the tail of an otherwise completed worker.
        keys.sort_unstable_by_key(|(_, size)| std::cmp::Reverse(*size));
        let cursor = std::sync::atomic::AtomicUsize::new(0);
        let (data, audio, map_catalog) = std::thread::scope(|scope| -> Result<_> {
            let store = &self;
            let workers = std::thread::available_parallelism()
                .map_or(1, usize::from)
                .min(10);
            let jobs: Vec<_> = (0..workers).map(|_| {
                scope.spawn(|| -> Result<_> {
                    let mut loaded = Vec::new();
                    loop {
                        let i = cursor.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(key, _)) = keys.get(i) else { break };
                        let name = &key[4..];
                        let mut map: crystal_assets::MapModule = self.decode(key)?;
                        let indices = self.required(&format!("indices/{name}"))?;
                        restore_indices(&mut map, indices)?;
                        map.scripts = self.code(&format!("code/{name}"))?;
                        let snapshot = super::RuntimeMapCatalogSnapshot::from_module(name, &map, None);
                        loaded.push((name.to_owned(), (map, snapshot)));
                    }
                    Ok(loaded)
                })
            }).collect();
            let phases = scope.spawn(|| self.decode::<Vec<Vec<crystal_assets::RuntimePresentationPhase>>>("title-phases"));
            let character_tail = scope.spawn(|| self.decode::<Definitions>("characters/tail"));
            let tile_tail = scope.spawn(|| self.decode("tilesets/tail"));
            let story_tail = scope.spawn(|| self.decode("story/tail"));
            let music: Vec<_> = (0..MUSIC_SECTIONS).map(|index| {
                scope.spawn(move || store.decode::<BTreeMap<String, crystal_audio::AudioProgram>>(
                    &format!("music/{index}"),
                ))
            }).collect();
            let cries = scope.spawn(|| self.decode("cries"));
            let bindings = scope.spawn(|| self.decode("audio-bindings"));
            let audio = scope.spawn(move || -> Result<_> {
                let mut audio = store.decode::<RuntimeAudioCatalog>("audio")?;
                audio.cries = finish(cries)?;
                for job in music {
                    audio.music.append(&mut finish(job)?);
                }
                let assets = installed_audio::restore(finish(bindings)?, &audio)?;
                mark("audio");
                Ok((audio, assets))
            });
            let catalog = scope.spawn(|| -> Result<_> {
                let data = self.decode::<GameDataSet>("catalog")?;
                mark("catalog");
                Ok(data)
            });
            let scripts = scope.spawn(|| self.decode::<Definitions>("scripts"));
            let script_tail = scope.spawn(|| self.decode::<Definitions>("scripts/tail"));
            let definitions = self.sections.contains_key("global-code").then(|| (
                scope.spawn(|| self.decode::<Definitions>("definitions")),
                scope.spawn(|| self.decode::<Definitions>("definitions/tail")),
            ));
            let global = scope.spawn(|| -> Result<_> {
                let mut bank = self.decode::<Option<crystal_assets::GlobalScriptModule>>("global")?;
                if let Some(bank) = &mut bank {
                    let bytes = self.required("global-indices")?;
                    let (indices, used) = bincode::decode_from_slice(bytes, bincode::config::standard())?;
                    ensure!(used == bytes.len(), "trailing global index data");
                    (
                        bank.script_text_bodies,
                        bank.script_text_commands,
                        bank.script_control_commands,
                        bank.script_flag_commands,
                        bank.script_object_commands,
                    ) = indices;
                    bank.scripts = self.code("global-code")?;
                }
                mark("global");
                Ok(bank)
            });
            let characters = scope.spawn(|| {
                let result = self.decode("characters");
                mark("characters");
                result
            });
            let animations = scope.spawn(|| self.decode("animation"));
            let tilesets = scope.spawn(|| {
                let result = self.decode("tilesets");
                mark("tilesets");
                result
            });
            let story = scope.spawn(|| {
                let result = self.decode("story");
                mark("story");
                result
            });
            let trainer = scope.spawn(|| {
                let result = self.decode("trainer");
                mark("trainer");
                result
            });
            let species = scope.spawn(|| {
                let result = self.decode("species");
                mark("species");
                result
            });
            let world = scope.spawn(|| {
                let result = self.decode("world");
                mark("world");
                result
            });
            let titles = scope.spawn(|| {
                let result = self.decode("titles");
                mark("titles");
                result
            });
            let events = scope.spawn(|| self.decode("events"));
            let mut maps = BTreeMap::new();
            let mut snapshots = Vec::with_capacity(keys.len());
            for job in jobs {
                for (name, (map, snapshot)) in finish(job)? {
                    maps.insert(name, map);
                    snapshots.push(snapshot);
                }
            }
            snapshots.sort_unstable_by(|a, b| a.map_name.cmp(&b.map_name));
            mark("maps");
            fn finish<T>(job: std::thread::ScopedJoinHandle<'_, Result<T>>) -> Result<T> {
                job.join().map_err(|_| anyhow::anyhow!("native catalog worker failed"))?
            }
            let mut data = finish(catalog)?;
            (data.trainers,) = finish(trainer)?;
            (data.pokemon, data.pokemon_frontpic_anim, data.pokedex_entries, data.learnsets, data.level_up_moves,) = finish(species)?;
            (data.map_attributes, data.map_blocks, data.runtime_map_metadata, data.wild_encounters, data.field_encounters,) = finish(world)?;
            (data.runtime_title_screen, data.battle_anim_bundle, data.sprite_anim_bundle,) = finish(titles)?;
            (data.story_event_script_constants, data.asm_text, data.phone_scripts,) = finish(events)?;
            // Join by map name in catalog order. The workers already
            // copied the object, event and block payloads.
            data.maps = maps;
            let map_catalog = snapshots.into_iter().map(|mut snapshot| {
                snapshot.metadata = snapshot.attributes.map_constant.as_deref()
                    .and_then(|key| data.runtime_map_metadata.get(key))
                    .map(super::RuntimeMapMetadataSnapshot::from_metadata);
                Arc::new(snapshot)
            }).collect();
            data.global_scripts = finish(global)?;
            if let Some(bank) = &mut data.global_scripts {
                let (head, tail) = definitions.context("missing global definitions")?;
                bank.definitions = finish(head)?;
                bank.definitions.append(&mut finish(tail)?);
            }
            let programs = &mut data.runtime_title_screen.program.subprograms;
            let phases = finish(phases)?;
            ensure!(programs.len() == phases.len(), "invalid title phase count");
            for (program, phases) in programs.iter_mut().zip(phases) {
                program.phases = phases;
            }
            data.npcs = finish(characters)?;
            data.npcs.append(&mut finish(character_tail)?);
            data.battle_animations = finish(animations)?;
            data.tilesets = finish(tilesets)?;
            data.tilesets.append(&mut finish(tile_tail)?);
            data.story_events = finish(story)?;
            data.story_events.append(&mut finish(story_tail)?);
            data.map_scripts = finish(scripts)?;
            data.map_scripts.append(&mut finish(script_tail)?);
            mark("catalog merge");
            let (audio, assets) = finish(audio)?;
            data.audio = assets;
            mark("join");
            Ok((data, audio, map_catalog))
        })?;
        drop(keys);
        mark("snapshots");
        Ok(CrystalRuntime {
            modpack,
            pack_identity,
            data: Arc::new(data),
            audio: Arc::new(audio),
            runtime_files: Arc::default(),
            trainer_portraits,
            map_catalog,
            presentation_cache: Arc::default(),
            runtime_asset_mount: Arc::new(RuntimeAssetMountCache {
                installation: Some(self),
                ..Default::default()
            }),
            viewport: GameViewport::default(),
            catalog_cache: Arc::default(),
        })
    }
}
