//! One set of lazy native decoders for both installed and editable artwork.
use std::borrow::Cow;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

#[cfg(feature = "standalone-artwork")]
#[derive(Clone, Copy)]
pub(crate) enum Embedded {
    Painting(&'static [u8]),
    Model(crate::model_storage::Source<'static>),
}

#[cfg(feature = "standalone-artwork")]
include!(concat!(env!("OUT_DIR"), "/standalone_artwork.rs"));

#[cfg(feature = "standalone-artwork")]
static INSTALLED: std::sync::OnceLock<()> = std::sync::OnceLock::new();

/// Select the executable's own artwork before the first model lookup.
/// Only the standalone entry point opts in, even when Cargo unifies features.
#[cfg(feature = "standalone-artwork")]
pub fn use_standalone_artwork() {
    INSTALLED.get_or_init(|| ());
}

pub(crate) fn installed() -> bool {
    #[cfg(feature = "standalone-artwork")]
    {
        INSTALLED.get().is_some()
    }
    #[cfg(not(feature = "standalone-artwork"))]
    false
}

pub(crate) enum Source {
    File(File),
    #[cfg(feature = "standalone-artwork")]
    Embedded(Embedded),
}

impl Source {
    pub(crate) fn read(self, limit: usize) -> io::Result<Cow<'static, [u8]>> {
        match self {
            Self::File(file) => {
                let mut bytes = Vec::new();
                file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
                Ok(Cow::Owned(bytes))
            }
            #[cfg(feature = "standalone-artwork")]
            Self::Embedded(art) => {
                let bytes = match art {
                    Embedded::Painting(png) => Cow::Borrowed(png),
                    Embedded::Model(source) => crate::model_storage::decode_bytes(source)
                        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?,
                };
                if bytes.len() > limit {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "oversized artwork"));
                }
                Ok(bytes)
            }
        }
    }
}

pub(crate) fn open(path: &Path) -> io::Result<Source> {
    #[cfg(feature = "standalone-artwork")]
    if installed() {
        let key = path.to_string_lossy().replace('\\', "/");
        return ARTWORK
            .binary_search_by(|&(name, _)| name.cmp(key.as_str()))
            .map(|index| Source::Embedded(ARTWORK[index].1))
            .map_err(|_| io::Error::from(io::ErrorKind::NotFound));
    }
    File::open(path).map(Source::File)
}

/// Check the executable's rendering inputs without starting a GPU or writing a save.
///
/// Returns an error if any required rig, painting or furniture asset is missing
/// or would fail the corresponding production decoder.
#[cfg(feature = "standalone-artwork")]
pub fn check_standalone_artwork() -> Result<(), String> {
    use crate::interior_models::{self, ModelKind};
    use crate::open_people::{self, PersonRig};

    if !installed() {
        return Err("standalone artwork has not been selected".into());
    }
    for name in open_people::PEOPLE {
        let path = format!("people/kenney/{name}.glb");
        let bytes = match open(Path::new(&path)) {
            Ok(file) => file
                .read(4 * 1024 * 1024)
                .map_err(|error| format!("embedded {path}: {error}"))?,
            Err(_) if !open_people::REQUIRED_PEOPLE.contains(&name) => continue,
            Err(error) => return Err(format!("embedded {path}: {error}")),
        };
        PersonRig::parse(&bytes).map_err(|error| format!("{path}: {error}"))?;
    }
    for name in open_people::npc_texture_names() {
        let path = format!("people/npc-textures/{name}.png");
        let bytes = open(Path::new(&path))
            .and_then(|source| source.read(4 * 1024 * 1024))
            .map_err(|error| format!("embedded {path}: {error}"))?;
        crate::npc_painting::decode(&bytes).map_err(|error| format!("{path}: {error}"))?;
    }
    for kind in [
        ModelKind::Bookcase,
        ModelKind::DiningTable,
        ModelKind::BedRed,
        ModelKind::Chair,
        ModelKind::Television,
    ] {
        if interior_models::selected_model(kind).is_none() {
            return Err(format!("missing or invalid embedded furniture {kind:?}"));
        }
    }
    Ok(())
}
