//! Battle artwork selected by trainer identity, independently of class.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::models::TrainerCatalog;
use serde::{Deserialize, Serialize};

/// Optional resource whose bytes participate in the existing pack identity.
pub const TRAINER_PORTRAIT_OVERRIDES_PATH: &str = "gfx/trainers/portrait-overrides.json";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrainerPortraitOverride {
    pub trainer_class: String,
    pub portrait: String,
}

/// Validated presentation bindings. Missing entries retain ordinary class art.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrainerPortraitOverrides {
    pub(crate) trainers: BTreeMap<String, TrainerPortraitOverride>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema_version: u8,
    trainers: BTreeMap<String, TrainerPortraitOverride>,
}

impl TrainerPortraitOverrides {
    /// Full-color pixels for the runtime-only cabin challenge, in 56×56 row order.
    ///
    /// # Errors
    /// Returns an error if the embedded palette or portrait grid is malformed.
    pub fn cabin_ryan_portrait() -> Result<Vec<[u8; 4]>> {
        crate::cast_pixels::portrait(
            "mn_cabin_ryan",
            include_bytes!("../../../planning/minnesota/npcs/cabin/mn_cabin_ryan.json"),
        )
    }

    /// Adena's battle and dialogue portrait in 56×56 row order.
    ///
    /// # Errors
    /// Returns an error if the embedded palette or portrait grid is malformed.
    pub fn cabin_adena_portrait() -> Result<Vec<[u8; 4]>> {
        crate::cast_pixels::portrait(
            "mn_cabin_adena",
            include_bytes!("../../../planning/minnesota/npcs/cabin/mn_cabin_adena.json"),
        )
    }

    /// Read the optional manifest and validate exact trainer/class references and banks.
    ///
    /// # Errors
    /// Rejects malformed manifests, unknown trainers, mismatched classes, unsafe
    /// portrait names, or missing/invalid native battle resources.
    pub fn from_runtime_files(
        files: &BTreeMap<String, Vec<u8>>,
        catalog: &TrainerCatalog,
    ) -> Result<Self> {
        let Some(bytes) = files.get(TRAINER_PORTRAIT_OVERRIDES_PATH) else {
            return Ok(Self::default());
        };
        let manifest: Manifest =
            serde_json::from_slice(bytes).context("trainer portrait overrides")?;
        ensure!(
            manifest.schema_version == 1,
            "unsupported trainer portrait override version"
        );
        for (id, entry) in &manifest.trainers {
            let trainer = catalog
                .get(id)
                .with_context(|| format!("unknown portrait trainer {id}"))?;
            ensure!(
                trainer.trainer_id == *id && trainer.trainer_class == entry.trainer_class,
                "portrait trainer class mismatch: {id}"
            );
            ensure!(
                valid_portrait_id(&entry.portrait),
                "invalid portrait identity: {}",
                entry.portrait
            );
            let stem = format!("gfx/trainers/{}", entry.portrait);
            let png = files
                .get(&format!("{stem}.png"))
                .context("missing override portrait PNG")?;
            ensure!(
                png.len() >= 24
                    && &png[..8] == b"\x89PNG\r\n\x1a\n"
                    && png[16..20] == 56_u32.to_be_bytes()
                    && png[20..24] == 56_u32.to_be_bytes(),
                "override portrait must be a native 56x56 PNG"
            );
            ensure!(
                files
                    .get(&format!("{stem}.2bpp"))
                    .is_some_and(|bytes| bytes.len() == 784),
                "override portrait must have a 784-byte tile bank"
            );
            ensure!(
                files
                    .get(&format!("{stem}.gbcpal"))
                    .is_some_and(|bytes| bytes.len() == 8),
                "override portrait must have an eight-byte palette"
            );
        }
        Ok(Self {
            trainers: manifest.trainers,
        })
    }

    /// Add the runtime cabin challengers and use dedicated Minneapolis rider
    /// portraits in older packs with the original Camper and Picnicker art.
    /// Custom art and the pack's serialized bindings remain untouched.
    ///
    /// # Errors
    /// Returns the same validation errors as [Self::from_runtime_files].
    pub fn for_display(
        files: &BTreeMap<String, Vec<u8>>,
        catalog: &TrainerCatalog,
    ) -> Result<Self> {
        let mut bindings = Self::from_runtime_files(files, catalog)?;
        // Road recruits arrive after the portrait manifest was authored.
        // Share the Northstar class banks of the actors they train with.
        for (id, source) in [
            ("MN_R03_T05", "MN_R03_T04"),
            ("MN_R03_T06", "MN_R02_T03"),
            ("MN_R03_T07", "MN_R06_T01"),
            ("MN_R03_T08", "MN_R03_T02"),
            ("MN_R03_T09", "MN_R03_T01"),
            ("MN_R03_T10", "MN_R05_T02"),
            ("MN_R03_T11", "MN_R05_T01"),
            ("MN_R03_T12", "MN_R02_T02"),
            ("MN_R10_T07", "MN_R05_T04"),
            ("MN_R10_T08", "MN_R05_T02"),
            ("MN_R10_T09", "MN_R04_T02"),
            ("MN_R10_T10", "MN_R06_T02"),
            ("MN_R10_T11", "MN_R09_T05"),
            ("MN_R10_T12", "MN_R09_T08"),
            ("MN_R10_T13", "MN_R08_T02"),
            ("MN_R10_T14", "MN_R11_T05"),
            ("MN_R10_T15", "MN_R11_T02"),
            ("MN_R10_T16", "MN_R08_T08"),
        ] {
            if let Some(entry) = bindings.trainers.get(source)
                && entry.portrait.starts_with("mn_portrait_")
                && catalog.get(id).is_some_and(|t| t.trainer_class == entry.trainer_class)
            {
                let portrait = entry.clone();
                bindings.trainers.entry(id.to_owned()).or_insert(portrait);
            }
        }
        // The cabin trainers join the catalog after pack publication.
        for (id, class, portrait) in [
            (crate::ryans_challenge::TRAINER, "FISHER", "mn_cabin_ryan"),
            (crate::ryans_challenge::ADENA_TRAINER, "COOLTRAINERF", "mn_cabin_adena"),
        ] {
            if catalog.get(id).is_some_and(|t| t.trainer_id == id && t.trainer_class == class) {
                bindings.trainers.entry(id.to_owned()).or_insert_with(|| TrainerPortraitOverride {
                    trainer_class: class.to_owned(),
                    portrait: portrait.to_owned(),
                });
            }
        }
        for (first, class, shared, rider, fingerprint) in [
            (
                1,
                "CAMPER",
                "mn_portrait_camper",
                "mn_city_cyclist_m",
                "2448a915121e507d555fb1c7cbad9e9994cae3f110b8621458f3645b75a6f394",
            ),
            (
                2,
                "PICNICKER",
                "mn_portrait_picnicker",
                "mn_city_cyclist_f",
                "99c524e65b99909528295f81e15498846f233680118a9701cef763e964b780a0",
            ),
        ] {
            if !original_cyclist_banks(files, shared, rider, fingerprint) {
                continue;
            }
            for number in (first..=18).step_by(2) {
                let id = format!("MN_EXTRA_MPLS_CYCLE_{number:02}");
                if let Some(entry) = bindings.trainers.get_mut(&id)
                    && entry.trainer_class == class
                    && entry.portrait == shared
                {
                    rider.clone_into(&mut entry.portrait);
                }
            }
        }
        bindings.inherit(catalog, "MN_CHAMPION_REMATCH", "MN_CHAMPION");
        Ok(bindings)
    }

    /// Give an installed trainer the same artwork as its same-class template.
    /// Explicit pack bindings always win, including custom portraits.
    pub fn inherit(&mut self, catalog: &TrainerCatalog, id: &str, template: &str) {
        if !self.trainers.contains_key(id)
            && let Some(binding) = self.trainers.get(template)
            && catalog.get(id).is_some_and(|trainer| trainer.trainer_class == binding.trainer_class)
        {
            self.trainers.insert(id.to_owned(), binding.clone());
        }
    }

    /// Resolve only an exact ID/class binding; other trainers retain class artwork.
    pub fn resolve(&self, trainer_id: &str, trainer_class: &str) -> String {
        self.trainers
            .get(trainer_id)
            .filter(|entry| entry.trainer_class == trainer_class)
            .map(|entry| entry.portrait.clone())
            .unwrap_or_else(|| trainer_class_portrait(trainer_class))
    }

    #[cfg(any(test, feature = "pack-authoring"))]
    pub(crate) fn to_json(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec_pretty(&Manifest {
            schema_version: 1,
            trainers: self.trainers.clone(),
        })?)
    }
}

// Match both complete legacy banks once at load time. Neither originally had
// a color companion, so adding one is also an explicit replacement.
fn original_cyclist_banks(
    files: &BTreeMap<String, Vec<u8>>,
    shared: &str,
    rider: &str,
    expected: &str,
) -> bool {
    use sha2::{Digest, Sha256};

    let mut hash = Sha256::new();
    for stem in [shared, rider] {
        if files.contains_key(&format!("gfx/trainers/{stem}.color.png")) {
            return false;
        }
        for extension in ["png", "2bpp", "gbcpal"] {
            let Some(bytes) = files.get(&format!("gfx/trainers/{stem}.{extension}")) else {
                return false;
            };
            hash.update((bytes.len() as u64).to_le_bytes());
            hash.update(bytes);
        }
    }
    format!("{:x}", hash.finalize()) == expected
}

pub(crate) fn valid_portrait_id(id: &str) -> bool {
    id.starts_with("mn_portrait_")
        && id.len() > "mn_portrait_".len()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

/// Convert a trainer class to its established battle resource stem.
pub fn trainer_class_portrait(trainer_class: &str) -> String {
    let normalized = trainer_class.trim().to_ascii_lowercase();
    if normalized == "pokemon_prof" {
        return "oak".into();
    }
    if normalized == "medium" {
        return normalized;
    }
    if normalized.ends_with('m') && !normalized.ends_with("_m") {
        format!("{}_m", &normalized[..normalized.len() - 1])
    } else if normalized.ends_with('f') && !normalized.ends_with("_f") {
        format!("{}_f", &normalized[..normalized.len() - 1])
    } else {
        normalized
    }
}
