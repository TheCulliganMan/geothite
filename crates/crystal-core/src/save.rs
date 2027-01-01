use std::{
    collections::BTreeSet,
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Deserializer, Serialize};
use thiserror::Error;

use sha2::{Digest, Sha256};

#[cfg(target_arch = "wasm32")]
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};

use crate::multiplayer::{fnv1a32_bytes, game_state_checksum};
use crate::player_appearance::PlayerAppearance;
use crate::state::GameState;

#[path = "save_recovery.rs"]
mod recovery;
pub use recovery::{
    read_save_slot_bytes, recover_save_primary, save_slot_exists, write_new_compatible_save,
};

const SAVE_MAGIC: &[u8; 12] = b"CRYSTALSAVE\0";
pub const SAVE_EXTENSION: &str = "crystalsave";
pub const SAVE_FORMAT_VERSION: u16 = 32;
const PRE_BELL_SAVE_VERSION: u16 = 31;
const PRE_OUTINGS_SAVE_VERSION: u16 = 30;
const PRE_DOUBLES_SAVE_VERSION: u16 = 29;
const PRE_CAPTURE_BALL_SAVE_VERSION: u16 = 28;
const SIX_CHOICE_APPEARANCE_SAVE_VERSION: u16 = 27;
const PRE_PLAYER_APPEARANCE_SAVE_VERSION: u16 = 26;
const PRE_REGIONAL_DAY_CARE_SAVE_VERSION: u16 = 25;
const PRE_SCALED_ROAMING_SAVE_VERSION: u16 = 24;

std::thread_local! {
    static SAVE_WIRE_VERSION: std::cell::Cell<u16> = const { std::cell::Cell::new(SAVE_FORMAT_VERSION) };
}

// Bincode is positional. Decode and verify the original checksum with exactly
// the fields that were present when the slot was written.
fn with_save_wire<T>(version: u16, operation: impl FnOnce() -> T) -> T {
    struct Restore(u16);
    impl Drop for Restore {
        fn drop(&mut self) {
            SAVE_WIRE_VERSION.set(self.0);
        }
    }
    let _restore = Restore(SAVE_WIRE_VERSION.replace(version));
    operation()
}

pub(crate) fn roaming_save_v24_wire() -> bool {
    SAVE_WIRE_VERSION.get() == PRE_SCALED_ROAMING_SAVE_VERSION
}

#[cfg(test)]
fn with_v24_roaming_wire<T>(operation: impl FnOnce() -> T) -> T {
    with_save_wire(PRE_SCALED_ROAMING_SAVE_VERSION, operation)
}

pub(crate) fn pre_regional_day_care_wire() -> bool {
    SAVE_WIRE_VERSION.get() <= PRE_REGIONAL_DAY_CARE_SAVE_VERSION
}

#[cfg(test)]
pub(crate) fn with_v25_day_care_wire<T>(operation: impl FnOnce() -> T) -> T {
    with_save_wire(PRE_REGIONAL_DAY_CARE_SAVE_VERSION, operation)
}

pub(crate) fn omit_legacy_appearance(_: &Option<PlayerAppearance>) -> bool {
    SAVE_WIRE_VERSION.get() <= PRE_PLAYER_APPEARANCE_SAVE_VERSION
}

pub(crate) fn omit_legacy_capture_ball(_: &Option<String>) -> bool {
    SAVE_WIRE_VERSION.get() <= PRE_CAPTURE_BALL_SAVE_VERSION
}

pub(crate) fn omit_legacy_doubles<T>(_: &T) -> bool {
    SAVE_WIRE_VERSION.get() <= PRE_DOUBLES_SAVE_VERSION
}

pub(crate) fn omit_legacy_outings(_: &crate::northstar::Northstar) -> bool {
    SAVE_WIRE_VERSION.get() <= PRE_OUTINGS_SAVE_VERSION
}

// The Bell override occupies a position in v32 even when empty.
// Only the original wire format may omit its bytes.
pub(crate) fn omit_before_v32<T>(_: &T) -> bool {
    SAVE_WIRE_VERSION.get() <= PRE_BELL_SAVE_VERSION
}

pub(crate) fn deserialize_since_v32<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    if !deserializer.is_human_readable() && SAVE_WIRE_VERSION.get() <= PRE_BELL_SAVE_VERSION {
        return Ok(T::default());
    }
    T::deserialize(deserializer)
}

pub(crate) fn deserialize_outings<'de, D>(
    deserializer: D,
) -> Result<crate::northstar::Northstar, D::Error>
where
    D: Deserializer<'de>,
{
    // Legacy Bincode states have no byte for this field. Leave the reader
    // positioned at the next field until the old checksum has been verified.
    if !deserializer.is_human_readable() && SAVE_WIRE_VERSION.get() <= PRE_OUTINGS_SAVE_VERSION {
        return Ok(crate::northstar::Northstar::default());
    }
    Deserialize::deserialize(deserializer)
}

pub(crate) fn deserialize_doubles<'de, D>(
    deserializer: D,
) -> Result<Option<Box<crate::battle::doubles::DoubleBattle>>, D::Error>
where
    D: Deserializer<'de>,
{
    // Existing active singles end at badge_boosts_enabled. Don't read the
    // next ScriptRuntimeMemory field as the new option discriminant.
    if !deserializer.is_human_readable() && SAVE_WIRE_VERSION.get() <= PRE_DOUBLES_SAVE_VERSION {
        return Ok(None);
    }
    Deserialize::deserialize(deserializer)
}

pub(crate) fn deserialize_capture_ball<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    // Pre-v29 saves have no option byte between caught data and mail.
    if !deserializer.is_human_readable() && SAVE_WIRE_VERSION.get() <= PRE_CAPTURE_BALL_SAVE_VERSION
    {
        return Ok(None);
    }
    Deserialize::deserialize(deserializer)
}

// The v27 option held six consecutive bytes. Keep the original order here
// even if the editor later moves its controls or introduces new choices.
pub(crate) fn serialize_appearance<S>(
    appearance: &Option<PlayerAppearance>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    if SAVE_WIRE_VERSION.get() == SIX_CHOICE_APPEARANCE_SAVE_VERSION
        && !serializer.is_human_readable()
    {
        return appearance
            .map(|a| {
                [
                    a.skin,
                    a.hair_style,
                    a.hair_color,
                    a.headwear,
                    a.outfit,
                    a.accent,
                ]
            })
            .serialize(serializer);
    }
    appearance.serialize(serializer)
}

pub(crate) fn deserialize_appearance<'de, D>(
    deserializer: D,
) -> Result<Option<PlayerAppearance>, D::Error>
where
    D: Deserializer<'de>,
{
    if deserializer.is_human_readable() {
        return Deserialize::deserialize(deserializer);
    }
    match SAVE_WIRE_VERSION.get() {
        ..=PRE_PLAYER_APPEARANCE_SAVE_VERSION => Ok(None),
        SIX_CHOICE_APPEARANCE_SAVE_VERSION => {
            let Some([skin, hair_style, hair_color, headwear, outfit, accent]) =
                Option::<[u8; 6]>::deserialize(deserializer)?
            else {
                return Ok(None);
            };
            // Reject impossible legacy indices even when the new editor adds
            // choices that happen to use them.
            if skin >= 6
                || hair_style >= 6
                || hair_color >= 8
                || headwear >= 4
                || outfit >= 8
                || accent >= 8
            {
                return Err(serde::de::Error::custom("invalid v27 player appearance"));
            }
            Ok(Some(PlayerAppearance {
                skin,
                hair_style,
                hair_color,
                headwear,
                outfit,
                accent,
                ..PlayerAppearance::default()
            }))
        }
        _ => Deserialize::deserialize(deserializer),
    }
}

const SAVE_VERSION_OFFSET: usize = SAVE_MAGIC.len();
const SAVE_PAYLOAD_LENGTH_OFFSET: usize = SAVE_VERSION_OFFSET + 2;
const SAVE_PAYLOAD_HASH_OFFSET: usize = SAVE_PAYLOAD_LENGTH_OFFSET + 4;
const SAVE_HEADER_LEN: usize = SAVE_PAYLOAD_HASH_OFFSET + 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SaveModpackIdentity {
    id: String,
    hash: String,
}

impl<'de> Deserialize<'de> for SaveModpackIdentity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RawSaveModpackIdentity {
            id: String,
            hash: String,
        }

        let raw = RawSaveModpackIdentity::deserialize(deserializer)?;
        SaveModpackIdentity::new(raw.id, raw.hash).map_err(serde::de::Error::custom)
    }
}

impl SaveModpackIdentity {
    pub fn new(id: impl Into<String>, hash: impl Into<String>) -> Result<Self, SaveError> {
        let identity = Self {
            id: id.into(),
            hash: hash.into(),
        };
        identity.validate()?;
        Ok(identity)
    }

    pub fn from_compiled_pack_bytes(
        id: impl Into<String>,
        compiled_pack_bytes: &[u8],
    ) -> Result<Self, SaveError> {
        if compiled_pack_bytes.is_empty() {
            return Err(SaveError::InvalidIdentity(
                "save modpack identity requires non-empty compiled pack bytes".to_string(),
            ));
        }
        let hash = sha256_hex(compiled_pack_bytes);
        Self::new(id, hash)
    }

    pub fn validate(&self) -> Result<(), SaveError> {
        Self::validate_id(&self.id)?;
        if self.hash.len() != 64
            || !self
                .hash
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(SaveError::InvalidIdentity(format!(
                "save modpack hash '{}' must be an exact 64-character lowercase SHA-256 hex digest",
                self.hash
            )));
        }
        Ok(())
    }

    pub fn validate_id(id: &str) -> Result<(), SaveError> {
        if id.is_empty() {
            return Err(SaveError::InvalidIdentity(
                "save modpack id is required".to_string(),
            ));
        }
        if id.trim() != id {
            return Err(SaveError::InvalidIdentity(
                "save modpack id must be exact and untrimmed".to_string(),
            ));
        }
        if !is_exact_modpack_id(id) {
            return Err(SaveError::InvalidIdentity(
                "save modpack id must be exact '+'-separated manifest ids using only ASCII letters, numbers, underscores, hyphens, or dots"
                    .to_string(),
            ));
        }
        for segment in id.split('+') {
            let lowered = segment.to_ascii_lowercase();
            if lowered.starts_with("fallback") || lowered.starts_with("legacy") {
                return Err(SaveError::InvalidIdentity(format!(
                    "save modpack id segment '{segment}' uses reserved runtime pack prefix"
                )));
            }
        }
        Ok(())
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn hash(&self) -> &str {
        &self.hash
    }
}

fn is_exact_modpack_id(value: &str) -> bool {
    if value.is_empty() || value.trim() != value {
        return false;
    }
    let mut seen = BTreeSet::new();
    for segment in value.split('+') {
        if segment.is_empty()
            || !segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
            || !seen.insert(segment)
        {
            return false;
        }
    }
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SaveMetadata {
    modpack: SaveModpackIdentity,
    pack_content_hash: String,
    created_frame: u64,
    saved_frame: u64,
    saved_state_hash: u32,
}

impl<'de> Deserialize<'de> for SaveMetadata {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RawSaveMetadata {
            modpack: SaveModpackIdentity,
            pack_content_hash: String,
            created_frame: u64,
            saved_frame: u64,
            saved_state_hash: u32,
        }

        let raw = RawSaveMetadata::deserialize(deserializer)?;
        let metadata = Self {
            modpack: raw.modpack,
            pack_content_hash: raw.pack_content_hash,
            created_frame: raw.created_frame,
            saved_frame: raw.saved_frame,
            saved_state_hash: raw.saved_state_hash,
        };
        metadata.validate().map_err(serde::de::Error::custom)?;
        Ok(metadata)
    }
}

impl SaveMetadata {
    fn new(
        modpack: SaveModpackIdentity,
        pack_content_hash: String,
        state: &GameState,
    ) -> Result<Self, SaveError> {
        let checksum = game_state_checksum(state).map_err(|error| {
            SaveError::InvalidState(format!(
                "failed to checksum save state for metadata: {error}"
            ))
        })?;
        let metadata = Self {
            modpack,
            pack_content_hash,
            created_frame: state.frame_counter,
            saved_frame: state.frame_counter,
            saved_state_hash: checksum.hash(),
        };
        metadata.validate()?;
        Ok(metadata)
    }

    pub fn validate(&self) -> Result<(), SaveError> {
        self.modpack.validate()?;
        validate_pack_content_hash(&self.pack_content_hash)?;
        if self.created_frame > self.saved_frame {
            return Err(SaveError::InvalidIdentity(format!(
                "save created_frame {} cannot exceed saved_frame {}",
                self.created_frame, self.saved_frame
            )));
        }
        Ok(())
    }

    pub fn modpack(&self) -> &SaveModpackIdentity {
        &self.modpack
    }

    pub fn pack_content_hash(&self) -> &str {
        &self.pack_content_hash
    }

    pub fn created_frame(&self) -> u64 {
        self.created_frame
    }

    pub fn saved_frame(&self) -> u64 {
        self.saved_frame
    }

    pub fn saved_state_hash(&self) -> u32 {
        self.saved_state_hash
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SaveGame {
    format_version: u16,
    metadata: SaveMetadata,
    state: GameState,
}

impl<'de> Deserialize<'de> for SaveGame {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RawSaveGame {
            format_version: u16,
            metadata: SaveMetadata,
            state: GameState,
        }

        let raw = RawSaveGame::deserialize(deserializer)?;
        let save = Self {
            format_version: raw.format_version,
            metadata: raw.metadata,
            state: raw.state,
        };
        save.validate().map_err(serde::de::Error::custom)?;
        Ok(save)
    }
}

impl SaveGame {
    fn new(
        mut state: GameState,
        modpack: SaveModpackIdentity,
        pack_content_hash: String,
    ) -> Result<Self, SaveError> {
        // SaveOptions explicitly clears the transient NO_TEXT_SCROLL bit in
        // the primary SRAM copy without mutating live WRAM.
        state.options.no_text_scroll = false;
        // SaveRTC clears the status byte and MBC3 carry bit only in the
        // persisted generation. The caller's live state remains sticky until
        // this save boundary, matching SRAM/hardware separation.
        state.time.normalize_rtc_for_save();
        // These two controls live in unsaved WRAM. SaveGameData can run while
        // wGameLogicPaused is raised, but Continue always reconstructs the
        // playable timer state instead of restoring either transient byte.
        state.game_logic_paused = false;
        state.game_timer_counting = false;
        let metadata = SaveMetadata::new(modpack, pack_content_hash, &state)?;
        let save = Self {
            format_version: SAVE_FORMAT_VERSION,
            metadata,
            state,
        };
        save.validate()?;
        Ok(save)
    }

    pub fn validate(&self) -> Result<(), SaveError> {
        if self.format_version != SAVE_WIRE_VERSION.get() {
            return Err(SaveError::UnsupportedVersion(self.format_version));
        }
        self.metadata.validate()?;
        if self.metadata.saved_frame != self.state.frame_counter {
            return Err(SaveError::FrameMismatch {
                metadata_frame: self.metadata.saved_frame,
                state_frame: self.state.frame_counter,
            });
        }
        let checksum = game_state_checksum(&self.state).map_err(|error| {
            SaveError::InvalidState(format!("failed to checksum save state: {error}"))
        })?;
        if self.metadata.saved_state_hash != checksum.hash() {
            return Err(SaveError::StateHashMismatch {
                expected: self.metadata.saved_state_hash,
                actual: checksum.hash(),
            });
        }
        self.state
            .validate_saved_state()
            .map_err(SaveError::InvalidState)?;
        Ok(())
    }

    pub fn format_version(&self) -> u16 {
        self.format_version
    }

    pub fn metadata(&self) -> &SaveMetadata {
        &self.metadata
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    pub fn into_state(self) -> GameState {
        self.state
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SaveGameSummary {
    format_version: u16,
    modpack: SaveModpackIdentity,
    pack_content_hash: String,
    created_frame: u64,
    saved_frame: u64,
    state_frame: u64,
    state_hash: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveSlotSummary {
    slot_id: String,
    path: PathBuf,
    summary: SaveGameSummary,
}

impl SaveSlotSummary {
    fn new(path: PathBuf, summary: SaveGameSummary) -> Result<Self, SaveError> {
        validate_save_path(&path)?;
        let file_stem = path
            .file_stem()
            .and_then(|file_stem| file_stem.to_str())
            .ok_or_else(|| {
                SaveError::InvalidIdentity(format!(
                    "save slot path {} must have a UTF-8 slot id",
                    path.display()
                ))
            })?;
        validate_save_slot_id(file_stem)?;
        Ok(Self {
            slot_id: file_stem.to_string(),
            path,
            summary,
        })
    }

    pub fn slot_id(&self) -> &str {
        &self.slot_id
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn summary(&self) -> &SaveGameSummary {
        &self.summary
    }
}

impl<'de> Deserialize<'de> for SaveGameSummary {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RawSaveGameSummary {
            format_version: u16,
            modpack: SaveModpackIdentity,
            pack_content_hash: String,
            created_frame: u64,
            saved_frame: u64,
            state_frame: u64,
            state_hash: u32,
        }

        let raw = RawSaveGameSummary::deserialize(deserializer)?;
        let summary = Self {
            format_version: raw.format_version,
            modpack: raw.modpack,
            pack_content_hash: raw.pack_content_hash,
            created_frame: raw.created_frame,
            saved_frame: raw.saved_frame,
            state_frame: raw.state_frame,
            state_hash: raw.state_hash,
        };
        summary.validate().map_err(serde::de::Error::custom)?;
        Ok(summary)
    }
}

impl SaveGameSummary {
    pub fn new(
        modpack: SaveModpackIdentity,
        pack_content_hash: String,
        state: &GameState,
    ) -> Result<Self, SaveError> {
        state
            .validate_saved_state()
            .map_err(SaveError::InvalidState)?;
        let checksum = game_state_checksum(state).map_err(|error| {
            SaveError::InvalidState(format!("failed to checksum save summary state: {error}"))
        })?;
        let summary = Self {
            format_version: SAVE_FORMAT_VERSION,
            modpack,
            pack_content_hash,
            created_frame: state.frame_counter,
            saved_frame: state.frame_counter,
            state_frame: state.frame_counter,
            state_hash: checksum.hash(),
        };
        summary.validate()?;
        Ok(summary)
    }

    pub fn from_save(save: &SaveGame) -> Result<Self, SaveError> {
        save.validate()?;
        Ok(Self {
            format_version: save.format_version,
            modpack: save.metadata.modpack.clone(),
            pack_content_hash: save.metadata.pack_content_hash.clone(),
            created_frame: save.metadata.created_frame,
            saved_frame: save.metadata.saved_frame,
            state_frame: save.state.frame_counter,
            state_hash: save.metadata.saved_state_hash,
        })
    }

    pub fn validate(&self) -> Result<(), SaveError> {
        if self.format_version != SAVE_FORMAT_VERSION {
            return Err(SaveError::UnsupportedVersion(self.format_version));
        }
        self.modpack.validate()?;
        validate_pack_content_hash(&self.pack_content_hash)?;
        if self.created_frame > self.saved_frame {
            return Err(SaveError::InvalidIdentity(format!(
                "save summary created_frame {} cannot exceed saved_frame {}",
                self.created_frame, self.saved_frame
            )));
        }
        if self.saved_frame != self.state_frame {
            return Err(SaveError::FrameMismatch {
                metadata_frame: self.saved_frame,
                state_frame: self.state_frame,
            });
        }
        Ok(())
    }

    pub fn format_version(&self) -> u16 {
        self.format_version
    }

    pub fn modpack(&self) -> &SaveModpackIdentity {
        &self.modpack
    }

    pub fn pack_content_hash(&self) -> &str {
        &self.pack_content_hash
    }

    pub fn created_frame(&self) -> u64 {
        self.created_frame
    }

    pub fn saved_frame(&self) -> u64 {
        self.saved_frame
    }

    pub fn state_frame(&self) -> u64 {
        self.state_frame
    }

    pub fn state_hash(&self) -> u32 {
        self.state_hash
    }
}

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("save path {path} must use .{expected}")]
    InvalidExtension {
        path: String,
        expected: &'static str,
    },
    #[error("save path {path} must not include {component} components")]
    InvalidPathComponent {
        path: String,
        component: &'static str,
    },
    #[error("failed to read save {path}: {source}")]
    Read {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to write save {path}: {source}")]
    Write {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to create save directory {path}: {source}")]
    CreateDirectory {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to read save directory {path}: {source}")]
    ReadDirectory {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("save {0} is not a Crystal Rust save")]
    InvalidMagic(String),
    #[error("save frame is shorter than the required header")]
    FrameTooShort,
    #[error("save uses unsupported format version {0}")]
    UnsupportedVersion(u16),
    #[error("save payload length {declared} does not match actual {actual}")]
    PayloadLengthMismatch { declared: usize, actual: usize },
    #[error("save payload hash {actual:#010x} does not match declared {expected:#010x}")]
    PayloadHashMismatch { expected: u32, actual: u32 },
    #[error("save payload must be non-empty")]
    EmptyPayload,
    #[error("save has {0} trailing bytes")]
    TrailingBytes(usize),
    #[error("failed to encode save: {0}")]
    Encode(String),
    #[error("failed to decode save: {0}")]
    Decode(String),
    #[error("{0}")]
    InvalidIdentity(String),
    #[error("invalid save state: {0}")]
    InvalidState(String),
    #[error("save metadata frame {metadata_frame} does not match state frame {state_frame}")]
    FrameMismatch {
        metadata_frame: u64,
        state_frame: u64,
    },
    #[error("save state hash {actual:#010x} does not match metadata {expected:#010x}")]
    StateHashMismatch { expected: u32, actual: u32 },
    #[error("save modpack hash {actual} does not match expected {expected}")]
    ModpackHashMismatch { expected: String, actual: String },
    #[error("save modpack id {actual} does not match expected {expected}")]
    ModpackIdMismatch { expected: String, actual: String },
    #[error("save pack content hash {actual} does not match expected {expected}")]
    PackContentHashMismatch { expected: String, actual: String },
}

fn write_save_game(path: impl AsRef<Path>, save: &SaveGame) -> Result<(), SaveError> {
    let path = path.as_ref();
    validate_save_path(path)?;
    save.validate()?;
    let bytes = encode_save_game_bytes(save)?;
    // Idle reconnect checks and repeated explicit saves must not rewrite an
    // identical generation. Compare both copies: a missing/damaged recovery
    // artifact still needs repair. Keep the on-disk format/share API unchanged.
    #[cfg(target_arch = "wasm32")]
    let unchanged = [path.to_path_buf(), save_backup_path(path)]
        .iter()
        .all(|artifact| {
            read_browser_save_bytes(artifact).ok().as_deref() == Some(bytes.as_slice())
        });
    #[cfg(not(target_arch = "wasm32"))]
    let unchanged = [path.to_path_buf(), save_backup_path(path)]
        .iter()
        .all(|artifact| std::fs::read(artifact).ok().as_deref() == Some(bytes.as_slice()));
    if unchanged {
        return Ok(());
    }
    #[cfg(target_arch = "wasm32")]
    {
        // Keep the recovery generation current before replacing the primary.
        // If a refresh interrupts the second write, Continue can still repair
        // the primary from the complete backup.
        write_primary_save_bytes(&save_backup_path(path), &bytes)?;
        write_primary_save_bytes(path, &bytes)?;
        return Ok(());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent).map_err(|source| SaveError::CreateDirectory {
                path: parent.display().to_string(),
                source,
            })?;
        }
        let backup = save_backup_path(path);
        if path.exists() {
            if backup.exists() {
                std::fs::remove_file(&backup).map_err(|source| SaveError::Write {
                    path: backup.display().to_string(),
                    source,
                })?;
            }
            std::fs::rename(path, &backup).map_err(|source| SaveError::Write {
                path: backup.display().to_string(),
                source,
            })?;
        }
        if let Err(error) = write_primary_save_bytes(path, &bytes) {
            if !path.exists() && backup.exists() {
                let _ = std::fs::rename(&backup, path);
            }
            return Err(error);
        }
        // SaveBackupOptions/PlayerData/PokemonData/Checksum copy the same current
        // generation after the primary save. A successful first save therefore
        // also has a complete recovery copy, rather than treating the backup as
        // a previous-generation undo slot.
        write_primary_save_bytes(&backup, &bytes)?;
        Ok(())
    }
}

pub fn save_backup_path(path: &Path) -> PathBuf {
    PathBuf::from(format!("{}.bak", path.display()))
}

#[cfg(target_arch = "wasm32")]
fn browser_deletion_key(path: &Path) -> String {
    // The full slot key can be tens of kilobytes. Keep the marker small and
    // distinct for each pack and local or multiplayer identity.
    let digest = sha256_hex(browser_save_storage_key(path).as_bytes());
    format!("crystal.deleted.v1.{digest}")
}

/// Reports explicit browser deletion to automatic save migration.
///
/// A new save or a manual restore takes precedence over the marker. Native
/// saves have no browser deletion history.
///
/// # Errors
/// Returns an error if browser storage cannot be inspected.
pub fn save_slot_was_deleted(path: &Path) -> Result<bool, SaveError> {
    #[cfg(target_arch = "wasm32")]
    {
        let storage = browser_save_storage().map_err(|source| SaveError::Read {
            path: path.display().to_string(),
            source,
        })?;
        storage
            .get_item(&browser_deletion_key(path))
            .map(|value| value.is_some())
            .map_err(|error| SaveError::Read {
                path: path.display().to_string(),
                source: browser_storage_error("check save deletion", error),
            })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = path;
        Ok(false)
    }
}

/// Removes the current primary and backup, returning whether either existed.
/// In browsers, also prevents automatic migration from older editions.
///
/// # Errors
/// Rejects invalid paths and reports failures to inspect or change storage.
pub fn erase_save_game(path: impl AsRef<Path>) -> Result<bool, SaveError> {
    let path = path.as_ref();
    validate_save_path(path)?;
    #[cfg(target_arch = "wasm32")]
    {
        let storage = browser_save_storage().map_err(|source| SaveError::Write {
            path: path.display().to_string(),
            source,
        })?;
        // Record intent first. If storage is full, leave both copies intact.
        storage
            .set_item(&browser_deletion_key(path), "1")
            .map_err(|error| SaveError::Write {
                path: path.display().to_string(),
                source: browser_storage_error("record save deletion", error),
            })?;
        let mut removed = false;
        for artifact in [path.to_path_buf(), save_backup_path(path)] {
            let key = browser_save_storage_key(&artifact);
            if storage
                .get_item(&key)
                .map_err(|error| SaveError::Read {
                    path: artifact.display().to_string(),
                    source: browser_storage_error("inspect browser save", error),
                })?
                .is_some()
            {
                storage
                    .remove_item(&key)
                    .map_err(|error| SaveError::Write {
                        path: artifact.display().to_string(),
                        source: browser_storage_error("remove browser save", error),
                    })?;
                removed = true;
            }
        }
        return Ok(removed);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut removed = false;
        for artifact in [path.to_path_buf(), save_backup_path(path)] {
            match std::fs::remove_file(&artifact) {
                Ok(()) => removed = true,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(source) => {
                    return Err(SaveError::Write {
                        path: artifact.display().to_string(),
                        source,
                    });
                }
            }
        }
        Ok(removed)
    }
}

fn write_primary_save_bytes(path: &Path, bytes: &[u8]) -> Result<(), SaveError> {
    #[cfg(target_arch = "wasm32")]
    {
        let storage = browser_save_storage().map_err(|source| SaveError::Write {
            path: path.display().to_string(),
            source,
        })?;
        return storage
            .set_item(&browser_save_storage_key(path), &BASE64.encode(bytes))
            .map_err(|error| SaveError::Write {
                path: path.display().to_string(),
                source: browser_storage_error("write browser save", error),
            });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let temporary = PathBuf::from(format!("{}.tmp-{}", path.display(), std::process::id()));
        std::fs::write(&temporary, bytes).map_err(|source| SaveError::Write {
            path: temporary.display().to_string(),
            source,
        })?;
        if let Err(source) = std::fs::rename(&temporary, path) {
            let _ = std::fs::remove_file(&temporary);
            return Err(SaveError::Write {
                path: path.display().to_string(),
                source,
            });
        }
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
const BROWSER_SAVE_STORAGE_PREFIX: &str = "crystal.save.v1.";

#[cfg(target_arch = "wasm32")]
fn browser_save_storage() -> Result<web_sys::Storage, std::io::Error> {
    web_sys::window()
        .ok_or_else(|| std::io::Error::other("browser window is unavailable"))?
        .local_storage()
        .map_err(|error| browser_storage_error("open browser save storage", error))?
        .ok_or_else(|| std::io::Error::other("browser local storage is unavailable"))
}

#[cfg(target_arch = "wasm32")]
fn browser_storage_error(context: &str, error: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{context}: {error:?}"))
}

#[cfg(target_arch = "wasm32")]
fn browser_save_storage_key(path: &Path) -> String {
    format!(
        "{BROWSER_SAVE_STORAGE_PREFIX}{}",
        path.to_string_lossy().replace('\\', "/")
    )
}

#[cfg(target_arch = "wasm32")]
fn read_browser_save_bytes(path: &Path) -> Result<Vec<u8>, SaveError> {
    let storage = browser_save_storage().map_err(|source| SaveError::Read {
        path: path.display().to_string(),
        source,
    })?;
    let encoded = storage
        .get_item(&browser_save_storage_key(path))
        .map_err(|error| SaveError::Read {
            path: path.display().to_string(),
            source: browser_storage_error("read browser save", error),
        })?
        .ok_or_else(|| SaveError::Read {
            path: path.display().to_string(),
            source: std::io::Error::new(std::io::ErrorKind::NotFound, "browser save not found"),
        })?;
    BASE64
        .decode(encoded)
        .map_err(|error| SaveError::Decode(format!("browser save {}: {error}", path.display())))
}

/// Encode a validated current-format save for download or sharing.
pub fn encode_save_game_bytes(save: &SaveGame) -> Result<Vec<u8>, SaveError> {
    save.validate()?;
    let encoded = bincode::serde::encode_to_vec(save, save_binary_config())
        .map_err(|error| SaveError::Encode(error.to_string()))?;
    if encoded.len() > u32::MAX as usize {
        return Err(SaveError::Encode(
            "encoded save exceeds binary payload length field".to_string(),
        ));
    }
    let mut bytes = Vec::with_capacity(SAVE_HEADER_LEN + encoded.len());
    bytes.extend_from_slice(SAVE_MAGIC);
    bytes.extend_from_slice(&SAVE_FORMAT_VERSION.to_be_bytes());
    bytes.extend_from_slice(&(encoded.len() as u32).to_be_bytes());
    bytes.extend_from_slice(&fnv1a32_bytes(&encoded).to_be_bytes());
    bytes.extend_from_slice(&encoded);
    Ok(bytes)
}

pub fn write_save_game_for_modpack(
    path: impl AsRef<Path>,
    state: GameState,
    modpack: &SaveModpackIdentity,
    pack_content_hash: &str,
) -> Result<(), SaveError> {
    modpack.validate()?;
    validate_pack_content_hash(pack_content_hash)?;
    let save = SaveGame::new(state, modpack.clone(), pack_content_hash.to_string())?;
    write_save_game(path, &save)
}

/// Write a checked migrated browser save as a single new primary generation.
/// The caller must ensure the destination does not already exist.
///
/// # Errors
/// Returns an error if the identity, state, destination, or write is invalid.
#[cfg(target_arch = "wasm32")]
pub fn write_migrated_save_without_backup(
    path: impl AsRef<Path>,
    state: GameState,
    modpack: &SaveModpackIdentity,
    pack_content_hash: &str,
) -> Result<(), SaveError> {
    let path = path.as_ref();
    validate_save_path(path)?;
    let save = SaveGame::new(state, modpack.clone(), pack_content_hash.to_owned())?;
    let bytes = encode_save_game_bytes(&save)?;
    write_primary_save_bytes(path, &bytes)
}

/// Set the source `_ResetClock` SRAM status without running the ordinary
/// SaveRTC boundary, which would clear the request again.
pub fn request_saved_clock_reset_for_modpack(
    path: impl AsRef<Path>,
    expected: &SaveModpackIdentity,
    expected_pack_content_hash: &str,
    expected_state_hash: u32,
) -> Result<(), SaveError> {
    let path = path.as_ref();
    let mut save = read_save_game_for_modpack(path, expected, expected_pack_content_hash)?;
    if save.metadata.saved_state_hash != expected_state_hash {
        return Err(SaveError::InvalidState(
            "saved clock password data changed before confirmation".into(),
        ));
    }
    save.state.time.rtc_status_flags = crate::systems::time::RTC_RESET;
    save.metadata.saved_state_hash = game_state_checksum(&save.state)
        .map_err(|error| SaveError::InvalidState(format!("clock reset checksum: {error}")))?
        .hash();
    save.validate()?;
    write_save_game(path, &save)
}

pub fn restart_saved_clock_for_modpack(
    path: impl AsRef<Path>,
    expected: &SaveModpackIdentity,
    expected_pack_content_hash: &str,
    expected_state_hash: u32,
    now_date: crate::systems::time::GameDate,
    now: crate::systems::time::ClockTime,
    target: crate::systems::time::ClockTime,
) -> Result<(), SaveError> {
    let path = path.as_ref();
    let mut save = read_save_game_for_modpack(path, expected, expected_pack_content_hash)?;
    if save.metadata.saved_state_hash != expected_state_hash {
        return Err(SaveError::InvalidState(
            "saved clock data changed before restart".into(),
        ));
    }
    save.state
        .time
        .set_manual_time(now_date, now.hour, now.minute, now.second, target);
    save.state.time.normalize_rtc_for_save();
    save.metadata.saved_state_hash = game_state_checksum(&save.state)
        .map_err(|error| SaveError::InvalidState(format!("clock restart checksum: {error}")))?
        .hash();
    save.validate()?;
    write_save_game(path, &save)
}

fn read_save_game(path: impl AsRef<Path>) -> Result<SaveGame, SaveError> {
    let path = path.as_ref();
    validate_save_path(path)?;
    #[cfg(target_arch = "wasm32")]
    let bytes = read_browser_save_bytes(path)?;
    #[cfg(not(target_arch = "wasm32"))]
    let bytes = std::fs::read(path).map_err(|source| SaveError::Read {
        path: path.display().to_string(),
        source,
    })?;
    read_save_game_bytes(&bytes, path.display().to_string())
}

pub fn read_save_game_for_modpack(
    path: impl AsRef<Path>,
    expected: &SaveModpackIdentity,
    expected_pack_content_hash: &str,
) -> Result<SaveGame, SaveError> {
    let path = path.as_ref();
    let save = match read_save_game(path) {
        Ok(save) => save,
        Err(primary_error) => {
            let backup = save_backup_path(path);
            #[cfg(target_arch = "wasm32")]
            let backup_bytes = match read_browser_save_bytes(&backup) {
                Ok(bytes) => bytes,
                Err(_) => return Err(primary_error),
            };
            #[cfg(not(target_arch = "wasm32"))]
            let backup_bytes = match std::fs::read(&backup) {
                Ok(bytes) => bytes,
                Err(_) => return Err(primary_error),
            };
            let save = match read_save_game_bytes(&backup_bytes, backup.display().to_string()) {
                Ok(save) => save,
                Err(_) => return Err(primary_error),
            };
            assert_save_matches_modpack(&save, expected, expected_pack_content_hash)?;
            let bytes = encode_save_game_bytes(&save)?;
            write_primary_save_bytes(path, &bytes)?;
            save
        }
    };
    assert_save_matches_modpack(&save, expected, expected_pack_content_hash)?;
    Ok(save)
}

pub fn read_save_game_summary_for_modpack(
    path: impl AsRef<Path>,
    expected: &SaveModpackIdentity,
    expected_pack_content_hash: &str,
) -> Result<SaveGameSummary, SaveError> {
    let save = read_save_game_for_modpack(path, expected, expected_pack_content_hash)?;
    SaveGameSummary::from_save(&save)
}

pub fn list_save_game_summaries_for_modpack(
    directory: impl AsRef<Path>,
    expected: &SaveModpackIdentity,
    expected_pack_content_hash: &str,
) -> Result<Vec<SaveSlotSummary>, SaveError> {
    let directory = directory.as_ref();
    validate_save_directory_path(directory)?;
    expected.validate()?;
    validate_pack_content_hash(expected_pack_content_hash)?;
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(directory).map_err(|source| SaveError::ReadDirectory {
        path: directory.display().to_string(),
        source,
    })? {
        let entry = entry.map_err(|source| SaveError::ReadDirectory {
            path: directory.display().to_string(),
            source,
        })?;
        paths.push(entry.path());
    }
    paths.sort();

    let mut summaries = Vec::with_capacity(paths.len());
    for path in paths {
        if path.extension().and_then(|extension| extension.to_str()) != Some(SAVE_EXTENSION) {
            continue;
        }
        validate_save_path(&path)?;
        let summary =
            match read_save_game_summary_for_modpack(&path, expected, expected_pack_content_hash) {
                Ok(summary) => summary,
                Err(
                    SaveError::ModpackIdMismatch { .. }
                    | SaveError::ModpackHashMismatch { .. }
                    | SaveError::PackContentHashMismatch { .. },
                ) => continue,
                Err(error) => return Err(error),
            };
        summaries.push(SaveSlotSummary::new(path, summary)?);
    }
    Ok(summaries)
}

fn read_save_game_bytes(
    bytes: &[u8],
    source_name: impl Into<String>,
) -> Result<SaveGame, SaveError> {
    let source_name = source_name.into();
    if !bytes.starts_with(SAVE_MAGIC) {
        return Err(SaveError::InvalidMagic(source_name.clone()));
    }
    if bytes.len() < SAVE_HEADER_LEN {
        return Err(SaveError::FrameTooShort);
    }
    let version = u16::from_be_bytes([bytes[SAVE_VERSION_OFFSET], bytes[SAVE_VERSION_OFFSET + 1]]);
    if !matches!(
        version,
        SAVE_FORMAT_VERSION
            | PRE_SCALED_ROAMING_SAVE_VERSION
            | PRE_REGIONAL_DAY_CARE_SAVE_VERSION
            | PRE_PLAYER_APPEARANCE_SAVE_VERSION
            | SIX_CHOICE_APPEARANCE_SAVE_VERSION
            | PRE_CAPTURE_BALL_SAVE_VERSION
            | PRE_DOUBLES_SAVE_VERSION
            | PRE_OUTINGS_SAVE_VERSION
            | PRE_BELL_SAVE_VERSION
    ) {
        return Err(SaveError::UnsupportedVersion(version));
    }
    let declared = u32::from_be_bytes([
        bytes[SAVE_PAYLOAD_LENGTH_OFFSET],
        bytes[SAVE_PAYLOAD_LENGTH_OFFSET + 1],
        bytes[SAVE_PAYLOAD_LENGTH_OFFSET + 2],
        bytes[SAVE_PAYLOAD_LENGTH_OFFSET + 3],
    ]) as usize;
    let actual = bytes.len() - SAVE_HEADER_LEN;
    if declared != actual {
        return Err(SaveError::PayloadLengthMismatch { declared, actual });
    }
    if declared == 0 {
        return Err(SaveError::EmptyPayload);
    }
    let expected_hash = u32::from_be_bytes([
        bytes[SAVE_PAYLOAD_HASH_OFFSET],
        bytes[SAVE_PAYLOAD_HASH_OFFSET + 1],
        bytes[SAVE_PAYLOAD_HASH_OFFSET + 2],
        bytes[SAVE_PAYLOAD_HASH_OFFSET + 3],
    ]);
    let payload = &bytes[SAVE_HEADER_LEN..];
    let actual_hash = fnv1a32_bytes(payload);
    if actual_hash != expected_hash {
        return Err(SaveError::PayloadHashMismatch {
            expected: expected_hash,
            actual: actual_hash,
        });
    }
    let decode = || {
        bincode::serde::decode_from_slice(payload, save_binary_config())
            .map_err(|error| SaveError::Decode(error.to_string()))
    };
    let (mut save, consumed): (SaveGame, usize) = with_save_wire(version, decode)?;
    if consumed != payload.len() {
        return Err(SaveError::TrailingBytes(payload.len() - consumed));
    }
    if save.format_version != version {
        return Err(SaveError::UnsupportedVersion(save.format_version));
    }
    if version != SAVE_FORMAT_VERSION {
        save.format_version = SAVE_FORMAT_VERSION;
        save.metadata.saved_state_hash = game_state_checksum(&save.state)
            .map_err(|error| SaveError::InvalidState(error.to_string()))?
            .hash();
    }
    save.validate()?;
    Ok(save)
}

pub fn read_save_game_bytes_for_modpack(
    bytes: &[u8],
    source_name: impl Into<String>,
    expected: &SaveModpackIdentity,
    expected_pack_content_hash: &str,
) -> Result<SaveGame, SaveError> {
    let save = read_save_game_bytes(bytes, source_name)?;
    assert_save_matches_modpack(&save, expected, expected_pack_content_hash)?;
    Ok(save)
}

pub fn read_save_game_summary_bytes_for_modpack(
    bytes: &[u8],
    source_name: impl Into<String>,
    expected: &SaveModpackIdentity,
    expected_pack_content_hash: &str,
) -> Result<SaveGameSummary, SaveError> {
    let save =
        read_save_game_bytes_for_modpack(bytes, source_name, expected, expected_pack_content_hash)?;
    SaveGameSummary::from_save(&save)
}

fn assert_save_matches_modpack(
    save: &SaveGame,
    expected: &SaveModpackIdentity,
    expected_pack_content_hash: &str,
) -> Result<(), SaveError> {
    expected.validate()?;
    validate_pack_content_hash(expected_pack_content_hash)?;
    save.validate()?;
    if save.metadata.modpack.id != expected.id {
        return Err(SaveError::ModpackIdMismatch {
            expected: expected.id.clone(),
            actual: save.metadata.modpack.id.clone(),
        });
    }
    if save.metadata.modpack.hash != expected.hash {
        return Err(SaveError::ModpackHashMismatch {
            expected: expected.hash.clone(),
            actual: save.metadata.modpack.hash.clone(),
        });
    }
    if save.metadata.pack_content_hash != expected_pack_content_hash {
        return Err(SaveError::PackContentHashMismatch {
            expected: expected_pack_content_hash.to_string(),
            actual: save.metadata.pack_content_hash.clone(),
        });
    }
    Ok(())
}

pub fn validate_pack_content_hash(hash: &str) -> Result<(), SaveError> {
    if hash.len() != 64
        || !hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(SaveError::InvalidIdentity(format!(
            "save pack content hash '{hash}' must be an exact 64-character lowercase SHA-256 hex digest"
        )));
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn validate_save_path(path: &Path) -> Result<(), SaveError> {
    let path_text = path.as_os_str().to_string_lossy();
    if path_text == "." || path_text.starts_with("./") || path_text.contains("/./") {
        return Err(SaveError::InvalidPathComponent {
            path: path.display().to_string(),
            component: "current-directory",
        });
    }
    if path_text == ".." || path_text.starts_with("../") || path_text.contains("/../") {
        return Err(SaveError::InvalidPathComponent {
            path: path.display().to_string(),
            component: "parent-directory",
        });
    }
    if path
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(SaveError::InvalidPathComponent {
            path: path.display().to_string(),
            component: "parent-directory",
        });
    }
    if path
        .components()
        .any(|component| matches!(component, Component::CurDir))
    {
        return Err(SaveError::InvalidPathComponent {
            path: path.display().to_string(),
            component: "current-directory",
        });
    }
    match path.extension().and_then(|extension| extension.to_str()) {
        Some(extension) if extension == SAVE_EXTENSION => {
            let file_stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .ok_or_else(|| {
                    SaveError::InvalidIdentity(format!(
                        "save path {} must have a UTF-8 slot id",
                        path.display()
                    ))
                })?;
            validate_save_slot_id(file_stem)
        }
        _ => Err(SaveError::InvalidExtension {
            path: path.display().to_string(),
            expected: SAVE_EXTENSION,
        }),
    }
}

fn validate_save_directory_path(path: &Path) -> Result<(), SaveError> {
    if path
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(SaveError::InvalidPathComponent {
            path: path.display().to_string(),
            component: "parent-directory",
        });
    }
    if path
        .components()
        .any(|component| matches!(component, Component::CurDir))
    {
        return Err(SaveError::InvalidPathComponent {
            path: path.display().to_string(),
            component: "current-directory",
        });
    }
    Ok(())
}

fn validate_save_slot_id(slot_id: &str) -> Result<(), SaveError> {
    if slot_id.is_empty()
        || slot_id.trim() != slot_id
        || !slot_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'+'))
    {
        return Err(SaveError::InvalidIdentity(format!(
            "save slot id '{slot_id}' must be exact ASCII using only letters, numbers, underscores, hyphens, dots, or plus signs"
        )));
    }
    Ok(())
}

fn save_binary_config() -> impl bincode::config::Config {
    bincode::config::standard()
        .with_little_endian()
        .with_fixed_int_encoding()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack_content_hash() -> &'static str {
        "0102030401020304010203040102030401020304010203040102030401020304"
    }

    fn test_save(state: GameState, modpack: SaveModpackIdentity) -> SaveGame {
        SaveGame::new(state, modpack, pack_content_hash().to_string()).expect("test save")
    }

    fn assert_invalid_save_identifier(save: &SaveGame, id: &str) {
        let error = encode_save_game_bytes(save).expect_err("invalid ID must prevent writing");
        assert!(
            matches!(error, SaveError::InvalidState(ref message) if message.contains(id)),
            "{error}"
        );

        // The writer rejects invalid state. Frame a malformed payload directly
        // so the reader must check the identifier even with a valid frame hash.
        let payload = bincode::serde::encode_to_vec(save, save_binary_config()).expect("payload");
        let mut bytes = Vec::from(*SAVE_MAGIC);
        bytes.extend_from_slice(&SAVE_FORMAT_VERSION.to_be_bytes());
        bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        bytes.extend_from_slice(&fnv1a32_bytes(&payload).to_be_bytes());
        bytes.extend_from_slice(&payload);
        let error = read_save_game_bytes_for_modpack(
            &bytes,
            "slot.crystalsave",
            save.metadata.modpack(),
            save.metadata.pack_content_hash(),
        )
        .expect_err("invalid ID must prevent loading");
        assert!(error.to_string().contains(id), "{error}");
    }

    #[test]
    fn binary_save_roundtrips_optional_roamer_hp() {
        for scaled_hp in [None, Some(353)] {
            let mut state = GameState::default();
            state.money = 1234;
            if let Some(hp) = scaled_hp {
                state.roaming_pokemon[0] = crate::state::RoamingPokemonState {
                    species: Some("RAIKOU".into()),
                    level: 100,
                    map_group: 1,
                    map_number: 1,
                    hp: 255,
                    scaled_hp: Some(hp),
                    dvs_be: [0x12, 0x34],
                };
            }
            let json = serde_json::to_value(&state.roaming_pokemon[0]).unwrap();
            assert_eq!(json.get("scaled_hp").is_some(), scaled_hp.is_some());
            let save = test_save(
                state,
                SaveModpackIdentity::new("core", pack_content_hash()).unwrap(),
            );
            let bytes = encode_save_game_bytes(&save).unwrap();
            let loaded = read_save_game_bytes(&bytes, "roamer.crystalsave").unwrap();
            assert_eq!(loaded, save);
            assert_eq!(loaded.state.roaming_pokemon[0].scaled_hp, scaled_hp);
        }
    }

    #[test]
    fn binary_save_migrates_v24_roamers_with_checksum_validation() {
        let mut state = GameState::default();
        state.money = 1234;
        state
            .script_runtime
            .memory
            .insert("GEOTHITE_TRAINER_WON_VioletGym_ABE".into(), "1".into());
        let mut old = test_save(
            state,
            SaveModpackIdentity::new("core", pack_content_hash()).unwrap(),
        );
        old.format_version = PRE_SCALED_ROAMING_SAVE_VERSION;
        old.metadata.saved_state_hash = with_v24_roaming_wire(|| game_state_checksum(&old.state))
            .unwrap()
            .hash();
        let mut bytes = with_v24_roaming_wire(|| encode_save_game_bytes(&old)).unwrap();
        bytes[SAVE_VERSION_OFFSET..SAVE_VERSION_OFFSET + 2]
            .copy_from_slice(&PRE_SCALED_ROAMING_SAVE_VERSION.to_be_bytes());
        let loaded = read_save_game_bytes(&bytes, "v24.crystalsave").unwrap();
        assert_eq!(loaded.state, old.state);
        assert_eq!(loaded.format_version, SAVE_FORMAT_VERSION);
        assert_eq!(
            loaded.metadata.saved_state_hash,
            game_state_checksum(&loaded.state).unwrap().hash()
        );
        assert!(!roaming_save_v24_wire());

        // A valid outer frame must not bypass the old state checksum while
        // migration updates the checksum to the new serialization layout.
        old.metadata.saved_state_hash ^= 1;
        let payload =
            with_v24_roaming_wire(|| bincode::serde::encode_to_vec(&old, save_binary_config()))
                .unwrap();
        let mut corrupt = SAVE_MAGIC.to_vec();
        corrupt.extend_from_slice(&PRE_SCALED_ROAMING_SAVE_VERSION.to_be_bytes());
        corrupt.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        corrupt.extend_from_slice(&fnv1a32_bytes(&payload).to_be_bytes());
        corrupt.extend_from_slice(&payload);
        assert!(matches!(
            read_save_game_bytes(&corrupt, "corrupt-v24.crystalsave"),
            Err(SaveError::Decode(_))
        ));
        assert!(!roaming_save_v24_wire());
    }

    #[test]
    fn binary_save_migrates_v25_without_reassigning_legacy_custody() {
        let mut state = GameState {
            money: 4523,
            ..GameState::default()
        };
        state.day_care.man.active = true;
        let mut old = test_save(
            state,
            SaveModpackIdentity::new("core", pack_content_hash()).unwrap(),
        );
        old.format_version = PRE_REGIONAL_DAY_CARE_SAVE_VERSION;
        old.metadata.saved_state_hash = with_v25_day_care_wire(|| game_state_checksum(&old.state))
            .unwrap()
            .hash();
        let mut bytes = with_v25_day_care_wire(|| encode_save_game_bytes(&old)).unwrap();
        bytes[SAVE_VERSION_OFFSET..SAVE_VERSION_OFFSET + 2]
            .copy_from_slice(&PRE_REGIONAL_DAY_CARE_SAVE_VERSION.to_be_bytes());
        let loaded = read_save_game_bytes(&bytes, "v25.crystalsave").unwrap();
        assert_eq!(loaded.state, old.state);
        assert_eq!(loaded.format_version, SAVE_FORMAT_VERSION);
        assert!(loaded.state.day_care_locations.is_empty());
        assert!(!pre_regional_day_care_wire());
        old.metadata.saved_state_hash ^= 1;
        let payload =
            with_v25_day_care_wire(|| bincode::serde::encode_to_vec(&old, save_binary_config()))
                .unwrap();
        let mut corrupt = SAVE_MAGIC.to_vec();
        corrupt.extend_from_slice(&PRE_REGIONAL_DAY_CARE_SAVE_VERSION.to_be_bytes());
        corrupt.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        corrupt.extend_from_slice(&fnv1a32_bytes(&payload).to_be_bytes());
        corrupt.extend_from_slice(&payload);
        assert!(matches!(
            read_save_game_bytes(&corrupt, "corrupt-v25.crystalsave"),
            Err(SaveError::Decode(_))
        ));
        assert!(!pre_regional_day_care_wire());
    }

    #[test]
    fn v30_trainer_keeps_the_original_checksum_then_saves_outings() {
        let state = GameState {
            player_name: "ELM".into(),
            money: 3_456,
            coins: 237,
            ..GameState::default()
        };
        let identity = SaveModpackIdentity::new("core", pack_content_hash()).expect("identity");
        let mut old = test_save(state, identity);
        let version = PRE_OUTINGS_SAVE_VERSION;
        old.format_version = version;
        old.metadata.saved_state_hash = with_save_wire(version, || game_state_checksum(&old.state))
            .expect("v30 state hash")
            .hash();
        let mut bytes = with_save_wire(version, || encode_save_game_bytes(&old)).expect("old layout");
        bytes[SAVE_VERSION_OFFSET..SAVE_VERSION_OFFSET + 2].copy_from_slice(&version.to_be_bytes());
        let loaded = read_save_game_bytes(&bytes, "pre-outings").expect("load v30");
        assert_eq!(loaded.state, old.state);
        let mut state = loaded.state;
        state.northstar.arcade.best[1] = 9_500;
        state.northstar.festival_stamps = 1 << 18;
        state.northstar.mail_route = Some((0, 1));
        let mut outings = test_save(state, old.metadata.modpack);
        let version = PRE_BELL_SAVE_VERSION;
        outings.format_version = version;
        let mut bytes = with_save_wire(version, || {
            outings.metadata.saved_state_hash = game_state_checksum(&outings.state)
                .expect("v31 state hash")
                .hash();
            encode_save_game_bytes(&outings)
        }).expect("v31 layout");
        bytes[SAVE_VERSION_OFFSET..SAVE_VERSION_OFFSET + 2].copy_from_slice(&version.to_be_bytes());
        let loaded = read_save_game_bytes(&bytes, "outings").expect("load v31");
        assert_eq!(loaded.state, outings.state);

        use crate::systems::time::BellSeason;
        for season in [None, Some(BellSeason::Winter), Some(BellSeason::Summer)] {
            let mut state = loaded.state.clone();
            state.time.bell_season = season;
            let new = test_save(state, loaded.metadata.modpack.clone());
            let bytes = encode_save_game_bytes(&new).expect("current layout");
            let restored = read_save_game_bytes(&bytes, "bell").expect("reload Bell season");
            assert_eq!(restored, new);
        }
    }

    #[test]
    fn binary_save_migrates_v26_with_original_player_art_and_checked_hash() {
        let state = GameState {
            player_name: "LAKE".to_owned(),
            player_gender: crate::state::PLAYER_GENDER_FEMALE,
            player_palette_id: 5,
            money: 1734,
            ..GameState::default()
        };
        let identity = SaveModpackIdentity::new("core", pack_content_hash()).expect("identity");
        let mut old = test_save(state, identity);
        let version = PRE_PLAYER_APPEARANCE_SAVE_VERSION;
        old.format_version = version;
        old.metadata.saved_state_hash = with_save_wire(version, || game_state_checksum(&old.state))
            .expect("original v26 checksum")
            .hash();
        let mut bytes = with_save_wire(version, || encode_save_game_bytes(&old))
            .expect("encode original v26 layout");
        bytes[SAVE_VERSION_OFFSET..SAVE_VERSION_OFFSET + 2].copy_from_slice(&version.to_be_bytes());

        let loaded = read_save_game_bytes(&bytes, "v26.crystalsave").expect("upgrade v26");
        assert_eq!(loaded.state, old.state);
        assert_eq!(loaded.state.player_appearance, None);
        assert_eq!(loaded.format_version, SAVE_FORMAT_VERSION);
        loaded.validate().expect("current checksum after migration");

        // A matching envelope checksum cannot excuse a corrupt state checksum.
        old.metadata.saved_state_hash ^= 1;
        let payload = with_save_wire(version, || {
            bincode::serde::encode_to_vec(&old, save_binary_config())
        })
        .expect("encode inconsistent state hash");
        bytes[SAVE_PAYLOAD_HASH_OFFSET..SAVE_HEADER_LEN]
            .copy_from_slice(&fnv1a32_bytes(&payload).to_be_bytes());
        bytes[SAVE_HEADER_LEN..].copy_from_slice(&payload);
        assert!(matches!(
            read_save_game_bytes(&bytes, "corrupt-v26.crystalsave"),
            Err(SaveError::Decode(_))
        ));
        assert_eq!(SAVE_WIRE_VERSION.get(), SAVE_FORMAT_VERSION);
    }

    #[test]
    fn binary_save_migrates_v27_without_changing_any_original_appearance_choices() {
        let identity = SaveModpackIdentity::new("core", pack_content_hash()).expect("identity");
        let state = GameState {
            player_name: "SKY".to_owned(),
            player_palette_id: 5,
            money: 2048,
            ..GameState::default()
        };
        let old = test_save(state, identity);
        let version = SIX_CHOICE_APPEARANCE_SAVE_VERSION;
        let mut metadata = old.metadata;

        // Assemble original bytes independently of the v27 adapter. The option
        // immediately followed the trainer's gender in the v26 state layout.
        let state_bytes = with_save_wire(PRE_PLAYER_APPEARANCE_SAVE_VERSION, || {
            bincode::serde::encode_to_vec(&old.state, save_binary_config())
        })
        .expect("base state");
        let prefix = bincode::serde::encode_to_vec(
            (
                &old.state.options,
                &old.state.player_name,
                old.state.player_id,
                old.state.secret_id,
                old.state.player_gender,
            ),
            save_binary_config(),
        )
        .expect("identity prefix");
        assert!(state_bytes.starts_with(&prefix));
        let mut fixture = |design: &[u8], corrupt_hash: bool| {
            let mut state = prefix.clone();
            state.extend_from_slice(design);
            state.extend_from_slice(&state_bytes[prefix.len()..]);
            metadata.saved_state_hash = fnv1a32_bytes(&state) ^ u32::from(corrupt_hash);
            let mut payload =
                bincode::serde::encode_to_vec((version, &metadata), save_binary_config())
                    .expect("legacy metadata");
            payload.extend_from_slice(&state);
            let mut bytes = SAVE_MAGIC.to_vec();
            bytes.extend_from_slice(&version.to_be_bytes());
            bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
            bytes.extend_from_slice(&fnv1a32_bytes(&payload).to_be_bytes());
            bytes.extend_from_slice(&payload);
            bytes
        };
        let classic = read_save_game_bytes(&fixture(&[0], false), "classic v27")
            .expect("load v27 without a design");
        assert_eq!(classic.state, old.state);
        let six_choices = [1, 5, 4, 7, 3, 6, 2];
        let loaded = read_save_game_bytes(&fixture(&six_choices, false), "custom v27")
            .expect("load v27 with six choices");
        let mut expected = old.state.clone();
        expected.player_appearance = Some(PlayerAppearance {
            skin: 5,
            hair_style: 4,
            hair_color: 7,
            headwear: 3,
            outfit: 6,
            accent: 2,
            ..PlayerAppearance::default()
        });
        assert_eq!(loaded.state, expected);
        assert_eq!(loaded.format_version, SAVE_FORMAT_VERSION);
        let upgraded = encode_save_game_bytes(&loaded).expect("save upgraded design");
        assert_eq!(
            read_save_game_bytes(&upgraded, "upgraded").expect("reload"),
            loaded
        );
        assert!(read_save_game_bytes(&fixture(&six_choices, true), "bad hash").is_err());
        assert!(read_save_game_bytes(&fixture(&[1, 5, 4, 7, 4, 6, 2], false), "bad hat").is_err());
        assert_eq!(SAVE_WIRE_VERSION.get(), SAVE_FORMAT_VERSION);
    }

    #[test]
    fn singles_keep_the_v29_wire_and_doubles_restore_both_decisions() {
        use crate::battle::doubles::{DoubleAction, DoubleTarget, DoubleTargetCursor};
        use crate::battle::turn::{BattleAction, BattleCombatState, BattleSide};
        use crate::models::{BaseStats, Dv, Pokemon, PokemonSpecies};
        use crate::state::ScriptRuntimeMemory;

        let mut species =
            PokemonSpecies::new_for_tests("CHIKORITA", BaseStats::new(45, 49, 65, 45, 49, 65));
        species.int_id = 152;
        let mon = Pokemon::new_for_tests(species, 12, Dv::default());
        let party = vec![mon.clone(), mon.clone()];
        let combat = BattleCombatState::new(mon.clone(), mon).with_parties(party.clone(), party);
        let mut memory = ScriptRuntimeMemory {
            active_battle_combat: Some(combat),
            script_value: Some("7".into()),
            ..Default::default()
        };
        let roundtrip = |version, memory: &ScriptRuntimeMemory| {
            with_save_wire(version, || {
                let bytes = bincode::serde::encode_to_vec(memory, save_binary_config())
                    .expect("encode combat and following fields");
                let (restored, consumed): (ScriptRuntimeMemory, _) =
                    bincode::serde::decode_from_slice(&bytes, save_binary_config())
                        .expect("read combat without consuming the next field");
                assert_eq!(consumed, bytes.len());
                assert_eq!(&restored, memory);
            });
        };
        roundtrip(PRE_DOUBLES_SAVE_VERSION, &memory);
        roundtrip(SAVE_FORMAT_VERSION, &memory);
        let combat = memory.active_battle_combat.as_mut().expect("active battle");
        assert!(combat.enable_doubles());
        combat.swap_partner(BattleSide::Player);
        let field = combat.doubles.as_mut().expect("double battle");
        field.queued = Some(DoubleAction {
            action: BattleAction::Move { slot: 0 },
            target: DoubleTarget::OtherOpponent,
        });
        field.target_cursor = Some(DoubleTargetCursor { move_slot: 2, target: DoubleTarget::Partner });
        roundtrip(SAVE_FORMAT_VERSION, &memory);
    }

    #[test]
    fn binary_save_migrates_v28_and_keeps_capture_balls_in_party_and_pc() {
        use crate::models::{BaseStats, Dv, Pokemon, PokemonSpecies};

        let mut species =
            PokemonSpecies::new_for_tests("CHIKORITA", BaseStats::new(45, 49, 65, 45, 49, 65));
        species.int_id = 152;
        let mut pokemon = Pokemon::new_for_tests(species, 5, Dv::default());
        pokemon.item = Some("BERRY".to_owned());
        let mut state = GameState::default();
        assert!(state.storage.party.add_pokemon(pokemon.clone()));
        assert!(state.storage.pc_boxes[0].add_pokemon(pokemon));
        state.sync_party_from_storage();

        let identity = SaveModpackIdentity::new("core", pack_content_hash()).expect("identity");
        let mut old = test_save(state, identity.clone());
        let version = PRE_CAPTURE_BALL_SAVE_VERSION;
        old.format_version = version;
        old.metadata.saved_state_hash = with_save_wire(version, || game_state_checksum(&old.state))
            .expect("v28 checksum")
            .hash();
        let mut bytes = with_save_wire(version, || encode_save_game_bytes(&old))
            .expect("encode original v28 layout");
        bytes[SAVE_VERSION_OFFSET..SAVE_VERSION_OFFSET + 2].copy_from_slice(&version.to_be_bytes());
        let loaded = read_save_game_bytes(&bytes, "v28").expect("upgrade a party and box");
        assert_eq!(loaded.state, old.state);
        assert_eq!(loaded.format_version, SAVE_FORMAT_VERSION);
        let mut state = loaded.into_state();
        let party = state.storage.party.pokemon[0].as_mut().expect("party");
        let boxed = state.storage.pc_boxes[0].pokemon[0].as_mut().expect("box");
        assert_eq!(party.capture_ball_id(), "POKE_BALL");
        assert_eq!(boxed.capture_ball_id(), "POKE_BALL");
        party.capture_ball_id = Some("GREAT_BALL".to_owned());
        boxed.capture_ball_id = Some("MASTER_BALL".to_owned());
        let mut save = test_save(state, identity);
        let bytes = encode_save_game_bytes(&save).expect("save ball identities");
        assert_eq!(
            read_save_game_bytes(&bytes, "current").expect("reload"),
            save
        );
        save.state.storage.pc_boxes[0].pokemon[0]
            .as_mut()
            .expect("box")
            .capture_ball_id = Some("MASTER BALL".into());
        assert_invalid_save_identifier(&save, "MASTER BALL");
    }

    #[test]
    fn binary_save_roundtrips_player_appearance_and_rejects_invalid_styles() {
        let design = PlayerAppearance {
            skin: 3,
            hair_style: 4,
            hair_color: 5,
            headwear: 1,
            outfit: 2,
            accent: 7,
            eyes: 1,
            iris: 1,
            marks: 1,
            glasses: 1,
            expression: 1,
            build: 1,
            jacket: 1,
            bottoms: 1,
            pants: 1,
            boots: 1,
            bag: 1,
            emblem: 1,
        };
        let mut state = GameState::default();
        let original = game_state_checksum(&state).expect("classic sprite");
        state.player_appearance = Some(design);
        assert_ne!(
            game_state_checksum(&state).expect("custom sprite"),
            original
        );
        let identity = SaveModpackIdentity::new("core", pack_content_hash()).expect("identity");
        let save = test_save(state, identity);
        let bytes = encode_save_game_bytes(&save).expect("encode design");
        let loaded = read_save_game_bytes(&bytes, "custom.crystalsave").expect("restore design");
        assert_eq!(loaded.state.player_appearance, Some(design));
        assert_eq!(loaded, save);
        let mut invalid = loaded.into_state();
        invalid.player_appearance = Some(PlayerAppearance {
            glasses: u8::MAX,
            ..design
        });
        assert!(invalid.validate_saved_state().is_err());
        assert!(
            serde_json::from_value::<GameState>(
                serde_json::to_value(invalid).expect("invalid design")
            )
            .is_err()
        );
    }

    #[test]
    fn career_pve_counters_roundtrip_through_current_binary_saves() {
        let identity = SaveModpackIdentity::new("core", pack_content_hash()).unwrap();
        for tracked in [false, true] {
            let mut state = GameState::default();
            if tracked {
                state.record_pve_battle(true);
                state.record_pve_battle(false);
            }
            let save = test_save(state, identity.clone());
            let bytes = encode_save_game_bytes(&save).unwrap();
            let restored = read_save_game_bytes(&bytes, "career test").unwrap();
            assert_eq!(restored, save);
            assert_eq!(restored.state.pve_battles(), if tracked { 2 } else { 0 });
            assert_eq!(restored.state.pve_wins(), if tracked { 1 } else { 0 });
        }
    }

    fn temp_save_path(name: &str) -> std::path::PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system time")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "crystal-core-save-{}-{unique}-{name}",
            std::process::id()
        ))
    }

    fn temp_save_dir(name: &str) -> std::path::PathBuf {
        let path = temp_save_path(name);
        std::fs::create_dir_all(&path).expect("create temp save dir");
        path
    }

    #[test]
    fn save_slot_accepts_composed_modpack_identity() {
        validate_save_slot_id("core-modular+all-251-catchable-v1+realtime-clock-local")
            .expect("generated composed-pack save name is valid");
        for invalid in ["../slot", "slot/name", "slot name", " slot"] {
            assert!(validate_save_slot_id(invalid).is_err());
        }
    }

    #[test]
    fn save_game_round_trips_as_binary_artifact() {
        let path = temp_save_path("slot.crystalsave");
        let mut state = GameState::default();
        state.frame_counter = 42;
        state.radio_tuning_knob = 52;
        state.pokedex.seen_species.insert("CHIKORITA".to_string());
        let mut sleeping_species = crate::models::PokemonSpecies::new_for_tests(
            "CHIKORITA",
            crate::models::BaseStats::new(45, 49, 65, 45, 49, 65),
        );
        sleeping_species.int_id = 152;
        let mut sleeping = crate::models::Pokemon::new_for_tests(
            sleeping_species,
            5,
            crate::models::Dv::default(),
        );
        sleeping.status = Some("SLEEP".to_string());
        sleeping.sleep_turns = 3;
        state.storage.party.pokemon[0] = Some(sleeping);
        state.sync_party_from_storage();
        state.overworld = crate::state::OverworldMemory::Active {
            map_name: "ROUTE_40".to_string(),
            tile: crate::world::map::TilePosition::new(4, 7),
            facing: crate::world::map::Direction::Down,
            mode: crate::world::movement::MovementMode::Normal,
        };
        state.pending_static_wild_terminal = Some(crate::state::PendingStaticWildBattleTerminal {
            origin_map_name: "ROUTE_40".to_string(),
            source_script: "RockSmashScript".to_string(),
            startbattle_command_index: 12,
            resume_command_index: 13,
            battle_type: "BATTLETYPE_NORMAL".to_string(),
            species: "SHUCKLE".to_string(),
            level: 15,
            pay_day_payout: 1_234,
            battle_result: 0,
            win_cleanup_applied: false,
        });
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let save = test_save(state.clone(), modpack.clone());

        write_save_game(&path, &save).expect("write save");
        let loaded = read_save_game(&path).expect("read save");
        let loaded_for_pack = read_save_game_for_modpack(&path, &modpack, pack_content_hash())
            .expect("read save for exact pack");

        assert_eq!(loaded.state, state);
        assert_eq!(loaded.state.radio_tuning_knob, 52);
        assert_eq!(loaded_for_pack, loaded);
        assert_eq!(loaded.metadata.modpack, modpack);
        assert_eq!(loaded.metadata.saved_frame, 42);
        let expected_state_hash = game_state_checksum(&state).expect("state checksum").hash();
        assert_eq!(loaded.metadata.saved_state_hash(), expected_state_hash);
        let summary = read_save_game_summary_for_modpack(&path, &modpack, pack_content_hash())
            .expect("read exact save summary");
        let direct_summary =
            SaveGameSummary::new(modpack.clone(), pack_content_hash().to_string(), &state)
                .expect("direct save summary");
        assert_eq!(summary.format_version(), SAVE_FORMAT_VERSION);
        assert_eq!(direct_summary, summary);
        assert_eq!(summary.modpack(), &modpack);
        assert_eq!(summary.pack_content_hash(), pack_content_hash());
        assert_eq!(summary.created_frame(), 42);
        assert_eq!(summary.saved_frame(), 42);
        assert_eq!(summary.state_frame(), 42);
        assert_eq!(summary.state_hash(), expected_state_hash);
        let bytes = std::fs::read(&path).expect("read raw save");
        let summary_from_bytes = read_save_game_summary_bytes_for_modpack(
            &bytes,
            "slot.crystalsave",
            &modpack,
            pack_content_hash(),
        )
        .expect("read exact save summary bytes");
        assert_eq!(summary_from_bytes, summary);
        assert!(bytes.starts_with(SAVE_MAGIC));
        assert_eq!(
            u16::from_be_bytes([bytes[SAVE_VERSION_OFFSET], bytes[SAVE_VERSION_OFFSET + 1]]),
            SAVE_FORMAT_VERSION
        );
        erase_save_game(&path).expect("erase save artifacts");
    }

    #[test]
    fn primary_save_clears_transient_no_text_scroll_option() {
        let path = temp_save_path("transient-no-text-scroll.crystalsave");
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let mut state = GameState::default();
        state.options.no_text_scroll = true;

        write_save_game_for_modpack(&path, state.clone(), &modpack, pack_content_hash())
            .expect("write save");
        let loaded =
            read_save_game_for_modpack(&path, &modpack, pack_content_hash()).expect("read save");

        assert!(
            state.options.no_text_scroll,
            "save must not mutate live WRAM"
        );
        assert!(
            !loaded.state().options.no_text_scroll,
            "SaveOptions clears NO_TEXT_SCROLL before writing primary SRAM"
        );
        erase_save_game(&path).expect("erase save artifacts");
    }

    #[test]
    fn save_does_not_persist_transient_game_timer_control_bytes() {
        let path = temp_save_path("transient-game-timer-controls.crystalsave");
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let mut state = GameState::default();
        state.set_game_timer_counting(true);
        state.set_game_logic_paused(true);

        write_save_game_for_modpack(&path, state.clone(), &modpack, pack_content_hash())
            .expect("write save");
        let loaded =
            read_save_game_for_modpack(&path, &modpack, pack_content_hash()).expect("read save");

        assert!(state.game_timer_counting, "save must not mutate live WRAM");
        assert!(state.game_logic_paused, "save must not mutate live WRAM");
        assert!(!loaded.state().game_timer_counting);
        assert!(!loaded.state().game_logic_paused);
        erase_save_game(&path).expect("erase save artifacts");
    }

    #[test]
    fn clock_reset_request_preserves_save_and_rejects_changed_generation() {
        let path = temp_save_path("clock-request.crystalsave");
        let identity = SaveModpackIdentity::new("core", pack_content_hash()).unwrap();
        let mut state = GameState::default();
        state.player_name = "CHRIS".into();
        state.player_id = 0x1234;
        state.money = 0x010203;
        write_save_game_for_modpack(&path, state, &identity, pack_content_hash()).unwrap();
        let before = read_save_game_for_modpack(&path, &identity, pack_content_hash()).unwrap();
        request_saved_clock_reset_for_modpack(
            &path,
            &identity,
            pack_content_hash(),
            before.metadata.saved_state_hash,
        )
        .unwrap();
        let requested = read_save_game_for_modpack(&path, &identity, pack_content_hash()).unwrap();
        let mut expected = before.clone();
        expected.state.time.rtc_status_flags = crate::systems::time::RTC_RESET;
        expected.metadata.saved_state_hash = game_state_checksum(&expected.state).unwrap().hash();
        assert_eq!(
            requested, expected,
            "password confirmation may change only RTC status and checksum"
        );
        let bytes = std::fs::read(&path).unwrap();
        assert!(
            request_saved_clock_reset_for_modpack(
                &path,
                &identity,
                pack_content_hash(),
                before.metadata.saved_state_hash
            )
            .is_err()
        );
        assert_eq!(
            std::fs::read(&path).unwrap(),
            bytes,
            "stale password must not overwrite a newer save"
        );
        let target = crate::systems::time::ClockTime::new(2, 13, 27, 0);
        let date = crate::systems::time::GameDate::new(2026, 10, 12);
        let now = crate::systems::time::ClockTime::new(0, 9, 5, 18);
        restart_saved_clock_for_modpack(
            &path,
            &identity,
            pack_content_hash(),
            requested.metadata.saved_state_hash,
            date,
            now,
            target,
        )
        .unwrap();
        let restarted = read_save_game_for_modpack(&path, &identity, pack_content_hash()).unwrap();
        expected
            .state
            .time
            .set_manual_time(date, now.hour, now.minute, now.second, target);
        expected.state.time.normalize_rtc_for_save();
        expected.metadata.saved_state_hash = game_state_checksum(&expected.state).unwrap().hash();
        assert_eq!(
            restarted, expected,
            "Continue clock restart must preserve the trainer and world"
        );
        assert_eq!(restarted.state.time.rtc_status_flags, 0);
        erase_save_game(&path).unwrap();
    }

    #[test]
    fn save_rtc_normalization_clears_only_the_persisted_status_and_carry() {
        use crate::systems::time::{B_RAMB_RTC_DH_CARRY, GameDate, RTC_DAYS_EXCEED_255, RTC_RESET};

        let path = temp_save_path("rtc-normalization.crystalsave");
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let mut state = GameState::default();
        state.time.current_date = GameDate::new(2024, 1, 1);
        state.time.registers.rtc_day_lo = 88;
        state.time.registers.rtc_day_hi = 1 << B_RAMB_RTC_DH_CARRY;
        state.time.rtc_status_flags = RTC_RESET | RTC_DAYS_EXCEED_255;
        let live_state = state.clone();

        write_save_game_for_modpack(&path, state, &modpack, pack_content_hash())
            .expect("write save");
        let loaded =
            read_save_game_for_modpack(&path, &modpack, pack_content_hash()).expect("read save");

        assert_eq!(
            live_state.time.rtc_status_flags,
            RTC_RESET | RTC_DAYS_EXCEED_255,
            "SaveRTC must not clear the live in-memory status byte"
        );
        assert_ne!(
            live_state.time.registers.rtc_day_hi & (1 << B_RAMB_RTC_DH_CARRY),
            0,
            "SaveRTC must not mutate the live emulated MBC3 register"
        );
        assert_eq!(loaded.state().time.rtc_status_flags, 0);
        assert_eq!(
            loaded.state().time.registers.rtc_day_hi & (1 << B_RAMB_RTC_DH_CARRY),
            0
        );

        let mut resumed = loaded.into_state();
        resumed
            .time
            .update_from_datetime(GameDate::new(2024, 1, 1), 12, 0, 0);
        assert_eq!(resumed.time.rtc_status_flags, 0);
        assert_eq!(
            resumed.time.registers.rtc_day_hi & (1 << B_RAMB_RTC_DH_CARRY),
            0,
            "the next host sample must not recreate the carry cleared at SaveRTC"
        );
        erase_save_game(&path).expect("erase save artifacts");
    }

    #[test]
    fn save_slot_index_lists_only_exact_pack_bound_crystalsaves() {
        let directory = temp_save_dir("slot-index");
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let mut first_state = GameState::default();
        first_state.frame_counter = 12;
        let mut second_state = GameState::default();
        second_state.frame_counter = 18;

        write_save_game_for_modpack(
            directory.join("b-slot.crystalsave"),
            second_state.clone(),
            &modpack,
            pack_content_hash(),
        )
        .expect("write second save");
        write_save_game_for_modpack(
            directory.join("a-slot.crystalsave"),
            first_state.clone(),
            &modpack,
            pack_content_hash(),
        )
        .expect("write first save");

        let slots = list_save_game_summaries_for_modpack(&directory, &modpack, pack_content_hash())
            .expect("list exact save slots");

        assert_eq!(slots.len(), 2);
        assert_eq!(slots[0].slot_id(), "a-slot");
        assert_eq!(slots[0].path(), directory.join("a-slot.crystalsave"));
        assert_eq!(slots[0].summary().state_frame(), 12);
        assert_eq!(slots[1].slot_id(), "b-slot");
        assert_eq!(slots[1].path(), directory.join("b-slot.crystalsave"));
        assert_eq!(slots[1].summary().state_frame(), 18);
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn save_slot_index_ignores_non_save_entries_and_skips_incompatible_saves() {
        let directory = temp_save_dir("slot-index-invalid");
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let other_modpack = SaveModpackIdentity::new(
            "other-pack",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");

        write_save_game_for_modpack(
            directory.join("slot.crystalsave"),
            GameState::default(),
            &modpack,
            pack_content_hash(),
        )
        .expect("write save");
        std::fs::write(directory.join("notes.txt"), b"not a save").expect("write non-save entry");

        let slots = list_save_game_summaries_for_modpack(&directory, &modpack, pack_content_hash())
            .expect("list ignores non-save entries");
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].slot_id(), "slot");
        std::fs::remove_file(directory.join("notes.txt")).expect("remove non-save entry");

        write_save_game_for_modpack(
            directory.join("other.crystalsave"),
            GameState::default(),
            &other_modpack,
            pack_content_hash(),
        )
        .expect("write incompatible save");
        let slots = list_save_game_summaries_for_modpack(&directory, &modpack, pack_content_hash())
            .expect("list skips incompatible save");
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].slot_id(), "slot");
        std::fs::remove_file(directory.join("other.crystalsave"))
            .expect("remove incompatible save");

        write_save_game_for_modpack(
            directory.join("other-hash.crystalsave"),
            GameState::default(),
            &SaveModpackIdentity::new(
                "core-modular",
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            )
            .expect("identity"),
            pack_content_hash(),
        )
        .expect("write incompatible hash save");
        let slots = list_save_game_summaries_for_modpack(&directory, &modpack, pack_content_hash())
            .expect("list skips incompatible save hash");
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].slot_id(), "slot");
        std::fs::remove_file(directory.join("other-hash.crystalsave"))
            .expect("remove incompatible hash save");

        write_save_game_for_modpack(
            directory.join("other-content.crystalsave"),
            GameState::default(),
            &modpack,
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        )
        .expect("write incompatible content save");
        let slots = list_save_game_summaries_for_modpack(&directory, &modpack, pack_content_hash())
            .expect("list skips incompatible content save");
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].slot_id(), "slot");
        std::fs::remove_file(directory.join("other-content.crystalsave"))
            .expect("remove incompatible content save");

        let bad_slot_error = write_save_game_for_modpack(
            directory.join("bad slot.crystalsave"),
            GameState::default(),
            &modpack,
            pack_content_hash(),
        )
        .expect_err("write must reject invalid slot name");
        assert!(matches!(
            bad_slot_error,
            SaveError::InvalidIdentity(message) if message.contains("save slot id")
        ));
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn save_slot_index_rejects_corrupt_crystalsaves_instead_of_hiding_them() {
        let directory = temp_save_dir("slot-index-corrupt");
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        write_save_game_for_modpack(
            directory.join("slot.crystalsave"),
            GameState::default(),
            &modpack,
            pack_content_hash(),
        )
        .expect("write save");
        std::fs::write(directory.join("corrupt.crystalsave"), b"not a save")
            .expect("write corrupt save");

        let error = list_save_game_summaries_for_modpack(&directory, &modpack, pack_content_hash())
            .expect_err("corrupt runtime save must not be hidden by slot listing");

        assert!(
            matches!(error, SaveError::InvalidMagic(path) if path.ends_with("corrupt.crystalsave"))
        );
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn save_path_rejects_json_extension() {
        let path = temp_save_path("slot.json");
        let save = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );

        let error = write_save_game(&path, &save).expect_err("json saves are not runtime saves");

        assert!(matches!(error, SaveError::InvalidExtension { .. }));
    }

    #[test]
    fn save_path_requires_explicit_crystalsave_extension() {
        let path = temp_save_path("slot");
        let save = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );

        let error = write_save_game(&path, &save).expect_err("missing extension is invalid");

        assert!(matches!(error, SaveError::InvalidExtension { .. }));
    }

    #[test]
    fn save_path_rejects_malformed_slot_id_before_write() {
        let path = temp_save_path("bad slot.crystalsave");
        let save = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );

        let error = write_save_game(&path, &save).expect_err("malformed slot id is invalid");

        assert!(matches!(
            error,
            SaveError::InvalidIdentity(message) if message.contains("save slot id")
        ));
    }

    #[test]
    fn save_paths_reject_current_and_parent_directory_aliases() {
        let save = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );
        let current_dir_error = write_save_game("saves/./slot.crystalsave", &save)
            .expect_err("save writes must reject current-directory aliases");
        assert!(matches!(
            current_dir_error,
            SaveError::InvalidPathComponent {
                component: "current-directory",
                ..
            }
        ));

        let parent_dir_error = read_save_game("saves/../slot.crystalsave")
            .expect_err("save reads must reject parent-directory aliases");
        assert!(matches!(
            parent_dir_error,
            SaveError::InvalidPathComponent {
                component: "parent-directory",
                ..
            }
        ));
    }

    #[test]
    fn save_rejects_trailing_bytes_and_bad_magic() {
        let path = temp_save_path("slot.crystalsave");
        let save = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );
        write_save_game(&path, &save).expect("write save");
        let mut bytes = std::fs::read(&path).expect("read raw save");
        bytes.push(0xff);

        assert!(matches!(
            read_save_game_bytes(&bytes, "slot.crystalsave"),
            Err(SaveError::PayloadLengthMismatch { .. })
        ));
        assert!(matches!(
            read_save_game_bytes(SAVE_MAGIC, "slot.crystalsave"),
            Err(SaveError::FrameTooShort)
        ));
        assert!(matches!(
            read_save_game_bytes(b"{\"sram\":{}}", "legacy.json"),
            Err(SaveError::InvalidMagic(_))
        ));
        erase_save_game(&path).expect("erase save artifacts");
    }

    #[test]
    fn framed_save_bytes_accept_transport_source_labels_without_path_coercion() {
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let save = test_save(GameState::default(), modpack.clone());
        let bytes = encode_save_game_bytes(&save).expect("encode framed save");

        let loaded = read_save_game_bytes_for_modpack(
            &bytes,
            "peer/session-1/checkpoint",
            &modpack,
            pack_content_hash(),
        )
        .expect("transport-labelled save bytes load by frame and pack identity");

        assert_eq!(loaded, save);
    }

    #[test]
    fn save_rejects_empty_payload_hash_mismatch_and_legacy_unframed_payloads() {
        let save = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );

        let mut empty = Vec::with_capacity(SAVE_HEADER_LEN);
        empty.extend_from_slice(SAVE_MAGIC);
        empty.extend_from_slice(&SAVE_FORMAT_VERSION.to_be_bytes());
        empty.extend_from_slice(&0_u32.to_be_bytes());
        empty.extend_from_slice(&fnv1a32_bytes(&[]).to_be_bytes());
        assert!(matches!(
            read_save_game_bytes(&empty, "slot.crystalsave"),
            Err(SaveError::EmptyPayload)
        ));

        let mut corrupt = encode_save_game_bytes(&save).expect("encode framed save");
        let expected = u32::from_be_bytes([
            corrupt[SAVE_PAYLOAD_HASH_OFFSET],
            corrupt[SAVE_PAYLOAD_HASH_OFFSET + 1],
            corrupt[SAVE_PAYLOAD_HASH_OFFSET + 2],
            corrupt[SAVE_PAYLOAD_HASH_OFFSET + 3],
        ]);
        let last = corrupt.last_mut().expect("payload byte");
        *last ^= 0x01;
        let actual = fnv1a32_bytes(&corrupt[SAVE_HEADER_LEN..]);
        assert!(matches!(
            read_save_game_bytes(&corrupt, "slot.crystalsave"),
            Err(SaveError::PayloadHashMismatch { expected: err_expected, actual: err_actual })
                if err_expected == expected && err_actual == actual
        ));

        let mut payload_with_trailing =
            bincode::serde::encode_to_vec(&save, save_binary_config()).expect("encode save");
        payload_with_trailing.push(0xff);
        let mut framed_trailing = Vec::with_capacity(SAVE_HEADER_LEN + payload_with_trailing.len());
        framed_trailing.extend_from_slice(SAVE_MAGIC);
        framed_trailing.extend_from_slice(&SAVE_FORMAT_VERSION.to_be_bytes());
        framed_trailing.extend_from_slice(&(payload_with_trailing.len() as u32).to_be_bytes());
        framed_trailing.extend_from_slice(&fnv1a32_bytes(&payload_with_trailing).to_be_bytes());
        framed_trailing.extend_from_slice(&payload_with_trailing);
        assert!(matches!(
            read_save_game_bytes(&framed_trailing, "slot.crystalsave"),
            Err(SaveError::TrailingBytes(1))
        ));

        let encoded =
            bincode::serde::encode_to_vec(&save, save_binary_config()).expect("encode legacy save");
        let mut legacy = SAVE_MAGIC.to_vec();
        legacy.extend_from_slice(&encoded);
        assert!(matches!(
            read_save_game_bytes(&legacy, "slot.crystalsave"),
            Err(SaveError::UnsupportedVersion(_))
        ));

        let mut framed_v14 = encode_save_game_bytes(&save).expect("encode current framed save");
        framed_v14[SAVE_VERSION_OFFSET..SAVE_VERSION_OFFSET + 2]
            .copy_from_slice(&14_u16.to_be_bytes());
        assert!(matches!(
            read_save_game_bytes(&framed_v14, "slot-v14.crystalsave"),
            Err(SaveError::UnsupportedVersion(14))
        ));

        #[derive(serde::Serialize)]
        struct LegacyRoamingPokemonStateV8 {
            species: String,
            level: u8,
            map_group: u16,
            map_number: u16,
            hp: u16,
            dvs: u16,
        }

        let mut prior_state = GameState::default();
        prior_state.roaming_pokemon[0] = crate::state::RoamingPokemonState {
            scaled_hp: None,
            species: Some("ROAMING_V9_SCHEMA_SENTINEL".to_string()),
            level: 40,
            map_group: 1,
            map_number: 1,
            hp: 1,
            dvs_be: [0x12, 0x34],
        };
        let prior_save = test_save(
            prior_state.clone(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );
        let mut prior_payload = bincode::serde::encode_to_vec(&prior_save, save_binary_config())
            .expect("encode current save payload");
        let current_roaming =
            bincode::serde::encode_to_vec(&prior_state.roaming_pokemon, save_binary_config())
                .expect("encode current roaming array");
        let history =
            bincode::serde::encode_to_vec(&prior_state.roaming_map_history, save_binary_config())
                .expect("encode current roaming history");
        let positions = prior_payload
            .windows(current_roaming.len())
            .enumerate()
            .filter_map(|(index, window)| (window == current_roaming).then_some(index))
            .collect::<Vec<_>>();
        assert_eq!(positions.len(), 1, "locate exact current roaming payload");
        let roaming_start = positions[0];
        let history_start = roaming_start + current_roaming.len();
        assert_eq!(
            &prior_payload[history_start..history_start + history.len()],
            history.as_slice(),
            "roaming history immediately follows the v9 roaming array"
        );
        let legacy_roaming = bincode::serde::encode_to_vec(
            vec![
                LegacyRoamingPokemonStateV8 {
                    species: "ROAMING_V9_SCHEMA_SENTINEL".to_string(),
                    level: 40,
                    map_group: 1,
                    map_number: 1,
                    hp: 1,
                    dvs: 0x1234,
                },
                LegacyRoamingPokemonStateV8 {
                    species: "ENTEI".to_string(),
                    level: 40,
                    map_group: 1,
                    map_number: 2,
                    hp: 1,
                    dvs: 0x5678,
                },
            ],
            save_binary_config(),
        )
        .expect("encode prior v8 roaming vector shape");
        prior_payload.splice(roaming_start..history_start + history.len(), legacy_roaming);
        let mut prior_under_v18 = SAVE_MAGIC.to_vec();
        prior_under_v18.extend_from_slice(&SAVE_FORMAT_VERSION.to_be_bytes());
        prior_under_v18.extend_from_slice(&(prior_payload.len() as u32).to_be_bytes());
        prior_under_v18.extend_from_slice(&fnv1a32_bytes(&prior_payload).to_be_bytes());
        prior_under_v18.extend_from_slice(&prior_payload);
        assert!(matches!(
            read_save_game_bytes(&prior_under_v18, "slot-v8-shape-under-v18.crystalsave"),
            Err(SaveError::Decode(_))
        ));
    }

    #[test]
    fn save_validates_modpack_identity_and_frame() {
        let mut save = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );
        save.metadata.saved_frame = 9;

        assert!(matches!(
            save.validate(),
            Err(SaveError::FrameMismatch {
                metadata_frame: 9,
                state_frame: 0
            })
        ));
        let mut hash_mismatch = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );
        let expected_hash = hash_mismatch.metadata.saved_state_hash;
        hash_mismatch.metadata.saved_state_hash ^= 1;
        assert!(matches!(
            hash_mismatch.validate(),
            Err(SaveError::StateHashMismatch { expected, actual })
                if expected == expected_hash ^ 1 && actual == expected_hash
        ));
        assert!(SaveModpackIdentity::new("core-modular", "not-a-hash").is_err());
        let uppercase_hash = SaveModpackIdentity::new(
            "core-modular",
            "ABCDEF12ABCDEF12ABCDEF12ABCDEF12ABCDEF12ABCDEF12ABCDEF12ABCDEF12",
        )
        .expect_err("hash is exact lowercase");
        assert!(
            uppercase_hash
                .to_string()
                .contains("exact 64-character lowercase SHA-256 hex digest"),
            "{uppercase_hash}"
        );
        let padded_id = SaveModpackIdentity::new(
            " core-modular ",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect_err("id is untrimmed");
        assert!(
            padded_id
                .to_string()
                .contains("id must be exact and untrimmed"),
            "{padded_id}"
        );
        let whitespace_id = SaveModpackIdentity::new(
            " ",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect_err("id whitespace is untrimmed");
        assert!(
            whitespace_id
                .to_string()
                .contains("id must be exact and untrimmed"),
            "{whitespace_id}"
        );
        let spaced_id = SaveModpackIdentity::new(
            "core modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect_err("id is a token");
        assert!(
            spaced_id.to_string().contains("separated manifest ids"),
            "{spaced_id}"
        );
        let joined_identity = SaveModpackIdentity::new(
            "core-modular+johto.plus",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("joined manifest ids are the canonical runtime pack id");
        assert_eq!(joined_identity.id(), "core-modular+johto.plus");
        for malformed_id in [
            "+core-modular",
            "core-modular+",
            "core-modular++johto",
            "core-modular+core-modular",
            "core-modular+johto/plus",
            "core-modular+johto plus",
        ] {
            let error = SaveModpackIdentity::new(
                malformed_id,
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect_err("malformed joined manifest ids are invalid");
            assert!(
                error.to_string().contains("separated manifest ids"),
                "{malformed_id}: {error}"
            );
        }
        for reserved_id in [
            "fallback-core",
            "legacy.core",
            "core-modular+fallback-johto",
            "core-modular+legacy_johto",
        ] {
            let error = SaveModpackIdentity::new(
                reserved_id,
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect_err("reserved runtime pack identities are invalid");
            assert!(
                error
                    .to_string()
                    .contains("uses reserved runtime pack prefix"),
                "{reserved_id}: {error}"
            );
        }
    }

    #[test]
    fn save_game_deserialize_rejects_invalid_frame_without_later_fixup() {
        let mut save = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );
        save.metadata.saved_frame = 7;
        let payload =
            bincode::serde::encode_to_vec(&save, save_binary_config()).expect("encode save");

        let error = match bincode::serde::decode_from_slice::<SaveGame, _>(
            &payload,
            save_binary_config(),
        ) {
            Ok(_) => panic!("invalid save frame must fail during SaveGame deserialize"),
            Err(error) => error.to_string(),
        };
        assert!(
            error.contains("save metadata frame 7 does not match state frame 0"),
            "{error}"
        );
    }

    #[test]
    fn corrupted_primary_save_recovers_from_backup_and_repairs_primary() {
        let path = temp_save_path("backup-recovery.crystalsave");
        let backup = save_backup_path(&path);
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");

        let mut first_state = GameState::default();
        first_state.frame_counter = 11;
        write_save_game(&path, &test_save(first_state.clone(), modpack.clone()))
            .expect("write first save");

        let mut second_state = first_state.clone();
        second_state.frame_counter = 12;
        write_save_game(&path, &test_save(second_state.clone(), modpack.clone()))
            .expect("write second save");
        assert!(backup.exists(), "second write should preserve a backup");

        std::fs::write(&path, b"truncated primary").expect("corrupt primary save");
        let recovered = read_save_game_for_modpack(&path, &modpack, pack_content_hash())
            .expect("recover valid backup");

        assert_eq!(recovered.state.frame_counter, second_state.frame_counter);
        assert_eq!(
            read_save_game(&path).expect("repaired primary").state,
            second_state
        );
        let backup_save = read_save_game_bytes(
            &std::fs::read(&backup).expect("read preserved backup"),
            backup.display().to_string(),
        )
        .expect("preserved backup");
        assert_eq!(backup_save.state, second_state);

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&backup);
    }

    #[test]
    fn identical_save_does_not_rewrite_but_repairs_its_backup() {
        let path = temp_save_path("deduplicated.crystalsave");
        let backup = save_backup_path(&path);
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .unwrap();
        let save = test_save(GameState::default(), modpack);
        write_save_game(&path, &save).unwrap();
        let primary_time = std::fs::metadata(&path).unwrap().modified().unwrap();
        let backup_time = std::fs::metadata(&backup).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        write_save_game(&path, &save).unwrap();
        assert_eq!(
            std::fs::metadata(&path).unwrap().modified().unwrap(),
            primary_time
        );
        assert_eq!(
            std::fs::metadata(&backup).unwrap().modified().unwrap(),
            backup_time
        );
        std::fs::write(&backup, b"damaged").unwrap();
        write_save_game(&path, &save).unwrap();
        assert_eq!(
            std::fs::read(&backup).unwrap(),
            std::fs::read(&path).unwrap()
        );
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_file(&backup).unwrap();
    }

    #[test]
    fn every_successful_save_refreshes_backup_with_the_current_state() {
        let path = temp_save_path("current-backup.crystalsave");
        let backup = save_backup_path(&path);
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let mut state = GameState::default();
        state.frame_counter = 11;

        write_save_game(&path, &test_save(state.clone(), modpack.clone()))
            .expect("write first save");
        assert!(
            backup.exists(),
            "SaveBackupPokemonData writes a recovery copy on the first successful save"
        );
        assert_eq!(
            read_save_game_bytes(
                &std::fs::read(&backup).expect("read first backup"),
                backup.display().to_string(),
            )
            .expect("decode first backup")
            .state,
            state
        );

        state.frame_counter = 12;
        write_save_game(&path, &test_save(state.clone(), modpack)).expect("write second save");
        assert_eq!(
            std::fs::read(&path).expect("read current primary bytes"),
            std::fs::read(&backup).expect("read current backup bytes"),
            "primary and recovery artifacts must commit the same encoded generation"
        );
        assert_eq!(
            read_save_game_bytes(
                &std::fs::read(&backup).expect("read refreshed backup"),
                backup.display().to_string(),
            )
            .expect("decode refreshed backup")
            .state,
            state,
            "the recovery copy must contain the same state as the newly committed primary"
        );

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&backup);
    }

    #[test]
    fn first_save_can_recover_from_a_corrupted_primary() {
        let path = temp_save_path("first-save-backup-recovery.crystalsave");
        let backup = save_backup_path(&path);
        let modpack = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let mut state = GameState::default();
        state.frame_counter = 37;
        write_save_game(&path, &test_save(state.clone(), modpack.clone()))
            .expect("write first save");

        std::fs::write(&path, b"corrupted first primary").expect("corrupt primary");
        let recovered = read_save_game_for_modpack(&path, &modpack, pack_content_hash())
            .expect("recover first save from current-generation backup");

        assert_eq!(recovered.state, state);
        assert_eq!(
            read_save_game(&path).expect("repaired primary").state,
            state
        );
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&backup);
    }

    #[test]
    fn save_json_payloads_reject_unknown_fields_without_identity_fallbacks() {
        let identity_error = serde_json::from_value::<SaveModpackIdentity>(serde_json::json!({
            "id": "core-modular",
            "hash": "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            "normalized_id": "CORE-MODULAR"
        }))
        .expect_err("modpack identity must not accept alternate ids")
        .to_string();
        assert!(
            identity_error.contains("unknown field `normalized_id`"),
            "{identity_error}"
        );

        let hash_error = serde_json::from_value::<SaveModpackIdentity>(serde_json::json!({
            "id": "core-modular",
            "hash": "ABCDEF12ABCDEF12ABCDEF12ABCDEF12ABCDEF12ABCDEF12ABCDEF12ABCDEF12"
        }))
        .expect_err("modpack identity hashes must validate during JSON load")
        .to_string();
        assert!(
            hash_error.contains("exact 64-character lowercase SHA-256 hex digest"),
            "{hash_error}"
        );

        let reserved_error = serde_json::from_value::<SaveModpackIdentity>(serde_json::json!({
            "id": "core-modular+fallback-save",
            "hash": "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd"
        }))
        .expect_err("modpack identity ids must validate during JSON load")
        .to_string();
        assert!(
            reserved_error.contains("uses reserved runtime pack prefix"),
            "{reserved_error}"
        );

        let metadata_frame_error = serde_json::from_value::<SaveMetadata>(serde_json::json!({
            "modpack": {
                "id": "core-modular",
                "hash": "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd"
            },
            "pack_content_hash": "0102030401020304010203040102030401020304010203040102030401020304",
            "created_frame": 9,
            "saved_frame": 8,
            "saved_state_hash": 0
        }))
        .expect_err("save metadata frame order must validate during JSON load")
        .to_string();
        assert!(
            metadata_frame_error.contains("created_frame 9 cannot exceed saved_frame 8"),
            "{metadata_frame_error}"
        );

        let metadata_identity_error = serde_json::from_value::<SaveMetadata>(serde_json::json!({
            "modpack": {
                "id": "legacy-pack",
                "hash": "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd"
            },
            "pack_content_hash": "0102030401020304010203040102030401020304010203040102030401020304",
            "created_frame": 8,
            "saved_frame": 8,
            "saved_state_hash": 0
        }))
        .expect_err("save metadata modpack must validate during JSON load")
        .to_string();
        assert!(
            metadata_identity_error.contains("uses reserved runtime pack prefix"),
            "{metadata_identity_error}"
        );

        let mut save_json = serde_json::to_value(test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        ))
        .expect("save json");
        save_json
            .as_object_mut()
            .expect("save object")
            .insert("legacy_sram".to_string(), serde_json::json!({}));

        let save_error = serde_json::from_value::<SaveGame>(save_json)
            .expect_err("save games must use the exact binary payload schema")
            .to_string();
        assert!(
            save_error.contains("unknown field `legacy_sram`"),
            "{save_error}"
        );
    }

    #[test]
    fn save_modpack_hash_must_match_runtime_pack() {
        let save = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );
        let expected = SaveModpackIdentity::new(
            "core-modular",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        )
        .expect("identity");

        let error = assert_save_matches_modpack(&save, &expected, pack_content_hash())
            .expect_err("mismatched modpack hashes must not load silently");

        assert!(matches!(error, SaveError::ModpackHashMismatch { .. }));

        let bytes = { encode_save_game_bytes(&save).expect("encode framed save") };
        assert!(matches!(
            read_save_game_bytes_for_modpack(
                &bytes,
                "slot.crystalsave",
                &expected,
                pack_content_hash()
            ),
            Err(SaveError::ModpackHashMismatch { .. })
        ));
        assert!(matches!(
            read_save_game_summary_bytes_for_modpack(
                &bytes,
                "slot.crystalsave",
                &expected,
                pack_content_hash()
            ),
            Err(SaveError::ModpackHashMismatch { .. })
        ));
        assert!(matches!(
            read_save_game_bytes_for_modpack(&bytes, "slot.json", &expected, pack_content_hash()),
            Err(SaveError::ModpackHashMismatch { .. })
        ));
    }

    #[test]
    fn save_modpack_match_requires_valid_save_payload() {
        let expected = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let mut save = test_save(GameState::default(), expected.clone());
        save.metadata.saved_frame = 9;

        assert!(matches!(
            assert_save_matches_modpack(&save, &expected, pack_content_hash()),
            Err(SaveError::FrameMismatch {
                metadata_frame: 9,
                state_frame: 0
            })
        ));
        assert!(matches!(
            SaveGameSummary::from_save(&save),
            Err(SaveError::FrameMismatch {
                metadata_frame: 9,
                state_frame: 0
            })
        ));
    }

    #[test]
    fn save_modpack_id_must_match_runtime_pack() {
        let save = test_save(
            GameState::default(),
            SaveModpackIdentity::new(
                "core-modular",
                "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
            )
            .expect("identity"),
        );
        let expected = SaveModpackIdentity::new(
            "other-pack",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");

        let error = assert_save_matches_modpack(&save, &expected, pack_content_hash())
            .expect_err("mismatched modpack ids must not load silently");

        assert!(matches!(error, SaveError::ModpackIdMismatch { .. }));
    }

    #[test]
    fn save_pack_content_hash_must_match_runtime_pack() {
        let expected = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let save = test_save(GameState::default(), expected.clone());

        let error = assert_save_matches_modpack(
            &save,
            &expected,
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        )
        .expect_err("mismatched pack content hashes must not load silently");

        assert!(matches!(error, SaveError::PackContentHashMismatch { .. }));

        let bytes = encode_save_game_bytes(&save).expect("encode framed save");
        assert!(matches!(
            read_save_game_bytes_for_modpack(
                &bytes,
                "slot.crystalsave",
                &expected,
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
            ),
            Err(SaveError::PackContentHashMismatch { .. })
        ));
    }

    #[test]
    fn save_validation_rejects_invalid_saved_state_identifiers() {
        let expected = SaveModpackIdentity::new(
            "core-modular",
            "1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd",
        )
        .expect("identity");
        let mut save = test_save(GameState::default(), expected.clone());
        save.state
            .flags
            .event_flags
            .insert("EVENT_BAD FLAG".to_string(), true);

        let error = save
            .state
            .validate_saved_state()
            .expect_err("saved flag ids must be exact");
        assert!(error.contains("EVENT_BAD FLAG"));
        let error = SaveGameSummary::new(
            expected.clone(),
            pack_content_hash().to_string(),
            save.state(),
        )
        .expect_err("save summaries must reject unsaveable state");
        assert!(
            matches!(error, SaveError::InvalidState(message) if message.contains("EVENT_BAD FLAG"))
        );

        assert_invalid_save_identifier(&save, "EVENT_BAD FLAG");

        let mut scene_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        scene_save_json["state"]["scenes"]["map_scenes"]["ElmsLab"] =
            serde_json::json!("SCENE ELMSLAB NOOP");
        scene_save_json["state"]["scenes"]["map_scene_indices"]["ElmsLab"] = serde_json::json!(1);
        let error = serde_json::from_value::<SaveGame>(scene_save_json)
            .expect_err("saved scene ids must be exact")
            .to_string();
        assert!(error.contains("SCENE ELMSLAB NOOP"));

        let mut runtime_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        runtime_save_json["state"]["script_runtime"]["next_script"] =
            serde_json::json!(" .Done@Script");
        let error = serde_json::from_value::<SaveGame>(runtime_save_json)
            .expect_err("saved script labels must be exact")
            .to_string();
        assert!(error.contains(" .Done@Script"));

        let mut runtime_event_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        runtime_event_save_json["state"]["script_runtime"]["current_music"] =
            serde_json::json!("MUSIC ROUTE 29");
        let error = serde_json::from_value::<SaveGame>(runtime_event_save_json)
            .expect_err("saved runtime event ids must be exact")
            .to_string();
        assert!(error.contains("MUSIC ROUTE 29"));

        let mut runtime_queue_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        runtime_queue_save_json["state"]["script_runtime"]["command_queue"] = serde_json::json!([{
            "origin_map_name": "TestMap",
            "command": "callasm",
            "target": "Queued Target",
            "bank": "BANK1",
            "source_script": "QueueScript",
            "command_index": 6
        }]);
        let error = serde_json::from_value::<SaveGame>(runtime_queue_save_json)
            .expect_err("saved runtime queues must be exact")
            .to_string();
        assert!(error.contains("Queued Target"));

        let mut state_identity_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        state_identity_save_json["state"]["active_repel_item"] = serde_json::json!("SUPER REPEL");
        let error = serde_json::from_value::<SaveGame>(state_identity_save_json)
            .expect_err("saved state identifiers must be exact")
            .to_string();
        assert!(error.contains("SUPER REPEL"));

        let mut overworld_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        overworld_save_json["state"]["overworld"] = serde_json::json!({
            "active": {
                "map_name": "Route 29",
                "tile": { "x": 1, "y": 2 },
                "facing": "down",
                "mode": "normal"
            }
        });
        let error = serde_json::from_value::<SaveGame>(overworld_save_json)
            .expect_err("saved overworld identifiers must be exact")
            .to_string();
        assert!(error.contains("Route 29"));

        let mut bag_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        bag_save_json["state"]["bag"]["items"] = serde_json::json!([{
            "item_id": "POTION",
            "quantity": 100
        }]);
        let error = serde_json::from_value::<SaveGame>(bag_save_json)
            .expect_err("saved bag metadata must be exact")
            .to_string();
        assert!(error.contains("items.POTION quantity 100 is outside stack range 1..=99"));

        let mut pc_bag_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        pc_bag_save_json["state"]["bag"]["pc_items"] = serde_json::json!([{
            "item_id": "POTION",
            "quantity": 100
        }]);
        let error = serde_json::from_value::<SaveGame>(pc_bag_save_json)
            .expect_err("saved PC item metadata must be exact")
            .to_string();
        assert!(error.contains("pc_items.POTION quantity 100 is outside stack range 1..=99"));

        let mut storage_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        let mut pc_box_json =
            serde_json::to_value(crate::models::PcBox::new(0)).expect("pc box json");
        pc_box_json["count"] = serde_json::json!(1);
        storage_save_json["state"]["storage"]["pc_boxes"] = serde_json::json!([pc_box_json]);
        let error = serde_json::from_value::<SaveGame>(storage_save_json)
            .expect_err("saved storage metadata must be exact")
            .to_string();
        assert!(error.contains("box count 1 must match filled pokemon slots 0"));

        let mut party_projection_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        party_projection_save_json["state"]["party"]["pokemon"][0] = serde_json::json!({
            "species": "CHIKORITA",
            "level": 6
        });
        let error = serde_json::from_value::<SaveGame>(party_projection_save_json)
            .expect_err("saved party projection must match storage")
            .to_string();
        assert!(error.contains("party projection") || error.contains("missing field"));

        let mut battle_cursor_save_json =
            serde_json::to_value(test_save(GameState::default(), expected.clone()))
                .expect("save json");
        battle_cursor_save_json["state"]["battle_active_enemy_party_index"] = serde_json::json!(0);
        let error = serde_json::from_value::<SaveGame>(battle_cursor_save_json)
            .expect_err("saved battle cursors must match active battle")
            .to_string();
        assert!(error.contains("battle_active_enemy_party_index"));
    }

    #[test]
    fn modpack_identity_hashes_compiled_pack_bytes() {
        let identity =
            SaveModpackIdentity::from_compiled_pack_bytes("core-modular", b"compiled-pack")
                .expect("identity");

        assert_eq!(identity.id, "core-modular");
        assert_eq!(
            identity.hash,
            "7563c469171e9467f67116b9ed207de1ec7b9180c4aebe7da709e6f991c1aa7f"
        );
        let empty = SaveModpackIdentity::from_compiled_pack_bytes("core-modular", b"")
            .expect_err("empty compiled pack bytes are not a runtime pack identity");
        assert!(
            empty
                .to_string()
                .contains("requires non-empty compiled pack bytes"),
            "{empty}"
        );
    }
}
