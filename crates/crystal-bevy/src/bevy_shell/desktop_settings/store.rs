use super::state::{Camera, Preferences};
use std::{
    io::{self, Write},
    path::Path,
};

pub(super) fn load(path: &Path, mut prefs: Preferences) -> io::Result<Preferences> {
    let bytes = match std::fs::read(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(prefs),
        result => result?,
    };
    let value: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    if let Some(volume) = value["volume"].as_u64() {
        prefs.volume = volume.min(100) as u8;
    }
    if let Some(muted) = value["muted"].as_bool() {
        prefs.muted = muted;
    }
    if let Some(auto) = value["auto_updates"].as_bool() {
        prefs.auto_updates = auto;
    }
    prefs.expanded_overworld = value["expanded_overworld"].as_bool().unwrap_or(false);
    // Version 1 always wrote false for Minnesota, even after changing
    // unrelated options. Only newer settings can record that choice.
    if (!prefs.view_3d
        || value["version"]
            .as_u64()
            .is_some_and(|version| version >= 2))
        && let Some(view) = value["view_3d"].as_bool()
    {
        prefs.view_3d = view;
    }
    if let Some(fullscreen) = value["fullscreen"].as_bool() {
        prefs.fullscreen = fullscreen;
    }
    let camera = &value["camera"];
    // Migrate saved eye-level views and the former wide starting pose.
    let old_default = camera["zoom"].as_f64() == Some(0.75)
        && camera["pitch"].as_f64() == Some(35.0)
        && camera["rotation"].as_f64() == Some(0.0);
    if camera["first_person"] == true || (value["version"] == 2 && old_default) {
        prefs.sanitize();
        return Ok(prefs);
    }
    prefs.camera = Camera {
        zoom: camera["zoom"]
            .as_f64()
            .map_or(prefs.camera.zoom, |value| value as f32),
        rotation: camera["rotation"]
            .as_f64()
            .map_or(prefs.camera.rotation, |value| value as f32),
        pitch: camera["pitch"]
            .as_f64()
            .map_or(prefs.camera.pitch, |value| value as f32),
    };
    prefs.sanitize();
    Ok(prefs)
}

pub(super) fn save(path: &Path, prefs: Preferences) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "settings directory"))?;
    std::fs::create_dir_all(parent)?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let pending = parent.join(format!(".settings-{}-{nonce:x}.tmp", std::process::id()));
    let mut output = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&pending)?;
    let data = serde_json::json!({ "version": 3, "auto_updates": prefs.auto_updates, "volume": prefs.volume, "muted": prefs.muted,
    "expanded_overworld": prefs.expanded_overworld,
    "view_3d": prefs.view_3d, "fullscreen": prefs.fullscreen, "camera": {
        "zoom": prefs.camera.zoom, "rotation": prefs.camera.rotation,
        "pitch": prefs.camera.pitch,
    }});
    let result = output
        .write_all(data.to_string().as_bytes())
        .and_then(|_| output.sync_all());
    drop(output);
    let result = result.and_then(|_| std::fs::rename(&pending, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&pending);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_settings_round_trip_and_atomic_updates_leave_no_scratch() {
        let directory =
            std::env::temp_dir().join(format!("geothite-settings-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("settings.json");
        let mut prefs = Preferences {
            volume: 30,
            auto_updates: false,
            expanded_overworld: true,
            muted: true,
            view_3d: true,
            ..Preferences::default()
        };
        save(&path, prefs).unwrap();
        let other_display = Preferences {
            fullscreen: !prefs.fullscreen,
            ..Preferences::default()
        };
        assert_eq!(load(&path, other_display).unwrap(), prefs);
        prefs.volume = 80;
        save(&path, prefs).unwrap();
        assert_eq!(load(&path, Preferences::default()).unwrap(), prefs);
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
        std::fs::write(
            &path,
            br#"{"volume":500,"camera":{"zoom":1e300,"pitch":-1000}}"#,
        )
        .unwrap();
        let loaded = load(&path, Preferences::default()).unwrap();
        assert!(loaded.auto_updates);
        assert!(!loaded.expanded_overworld);
        assert_eq!(loaded.volume, 100);
        assert_eq!(loaded.camera.zoom, 1.0);
        assert_eq!(loaded.camera.pitch, 5.0);
        std::fs::write(&path, br#"{"version":1,"view_3d":false,"volume":20}"#).unwrap();
        let migrated = load(&path, prefs).unwrap();
        assert!(migrated.view_3d);
        assert_eq!(migrated.volume, 20);
        let defaults = Preferences {
            camera: Camera { zoom: 1.6, rotation: 0., pitch: 47. },
            ..prefs
        };
        for camera in [
            serde_json::json!({"first_person":true,"pitch":-30,"zoom":1}),
            serde_json::json!({"zoom":0.75,"pitch":35,"rotation":0}),
        ] {
            let old = serde_json::json!({"version":2,"camera":camera,"volume":40});
            std::fs::write(&path, old.to_string()).unwrap();
            let migrated = load(&path, defaults).unwrap();
            assert_eq!(migrated.camera, defaults.camera);
            assert_eq!(migrated.volume, 40);
        }
        let custom = Camera { zoom: 0.75, rotation: 0., pitch: 35. };
        save(&path, Preferences { camera: custom, ..defaults }).unwrap();
        assert_eq!(load(&path, defaults).unwrap().camera, custom);
        save(&path, Preferences::default()).unwrap();
        assert!(!load(&path, prefs).unwrap().view_3d);
        std::fs::remove_dir_all(directory).unwrap();
    }
}
