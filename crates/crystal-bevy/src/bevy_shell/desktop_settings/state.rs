//! Presentation preferences stay separate from the cartridge's game options.
// Camera presets and extra actions are exposed through the AppKit menus.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Camera {
    pub zoom: f32,
    pub rotation: f32,
    pub pitch: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            rotation: 0.0,
            pitch: 45.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Preferences {
    pub volume: u8,
    pub muted: bool,
    pub auto_updates: bool,
    pub expanded_overworld: bool,
    pub view_3d: bool,
    pub camera: Camera,
    pub fullscreen: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            volume: 100,
            muted: false,
            auto_updates: true,
            expanded_overworld: false,
            view_3d: false,
            camera: Camera::default(),
            // Steam's handheld launch hint only supplies the initial preference.
            // A saved window choice still wins, including on a docked Deck.
            fullscreen: cfg!(all(target_os = "linux", feature = "standalone"))
                && std::env::var_os("SteamDeck").is_some_and(|value| value == "1"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Preset {
    Default,
    Close,
    Wide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    #[cfg(feature = "standalone")]
    Save(SaveAction),
    #[cfg(feature = "standalone")]
    ShowSettings,
    #[cfg(feature = "standalone")]
    AutomaticUpdates,
    #[cfg(feature = "standalone")]
    CheckUpdates,
    #[cfg(all(feature = "standalone", feature = "fullscreen-scaling"))]
    Overworld,
    Volume(u8),
    Mute,
    Toggle3d,
    Camera(Preset),
    ResetCamera,
    Fullscreen,
    Reset,
}

#[cfg(feature = "standalone")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SaveAction {
    ManageSaves,
    SaveNow,
    Snapshot,
    NextBackup,
    RestoreBackup,
    OpenFolder,
}

impl Preferences {
    pub fn gain(self) -> f32 {
        if self.muted {
            0.0
        } else {
            f32::from(self.volume.min(100)) / 100.0
        }
    }

    pub fn sanitize(&mut self) {
        let finite = |value: f32, default: f32| if value.is_finite() { value } else { default };
        self.volume = self.volume.min(100);
        self.camera.zoom = finite(self.camera.zoom, 1.0).clamp(0.0, 5.0);
        self.camera.rotation = finite(self.camera.rotation, 0.0).rem_euclid(8.0);
        self.camera.pitch = finite(self.camera.pitch, 45.0).clamp(5.0, 85.0);
    }

    pub fn apply(&mut self, action: Action, defaults: Self) {
        match action {
            #[cfg(feature = "standalone")]
            Action::AutomaticUpdates => self.auto_updates = !self.auto_updates,
            #[cfg(feature = "standalone")]
            Action::ShowSettings | Action::CheckUpdates | Action::Save(_) => {}
            Action::Volume(volume) => {
                self.volume = volume.min(100);
                self.muted = false;
            }
            Action::Mute => self.muted = !self.muted,
            Action::Toggle3d => self.view_3d = !self.view_3d,
            Action::Camera(preset) => {
                self.view_3d = true;
                (self.camera.zoom, self.camera.pitch) = match preset {
                    Preset::Close => (3.0, 45.0),
                    Preset::Wide => (0.0, 45.0),
                    Preset::Default => (defaults.camera.zoom, defaults.camera.pitch),
                };
            }
            Action::ResetCamera => self.camera = defaults.camera,
            #[cfg(all(feature = "standalone", feature = "fullscreen-scaling"))]
            Action::Overworld => self.expanded_overworld = !self.expanded_overworld,
            Action::Fullscreen => self.fullscreen = !self.fullscreen,
            Action::Reset => *self = defaults,
        }
        self.sanitize();
    }

    pub fn selected_camera(self, default: Camera) -> Option<Preset> {
        if (self.camera.zoom - default.zoom).abs() < 0.01
            && (self.camera.pitch - default.pitch).abs() < 0.01
        {
            return Some(Preset::Default);
        }
        if (self.camera.pitch - 45.0).abs() > 0.01 {
            return None;
        }
        match self.camera.zoom {
            zoom if (zoom - 3.0).abs() < 0.01 => Some(Preset::Close),
            zoom if zoom.abs() < 0.01 => Some(Preset::Wide),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mute_restores_the_selected_volume_and_zero_survives_unmute() {
        let defaults = Preferences::default();
        let mut prefs = defaults;
        prefs.apply(Action::Volume(25), defaults);
        assert_eq!(prefs.gain(), 0.25);
        prefs.apply(Action::Mute, defaults);
        assert_eq!(prefs.gain(), 0.0);
        prefs.apply(Action::Mute, defaults);
        assert_eq!(prefs.gain(), 0.25);
        prefs.apply(Action::Volume(0), defaults);
        prefs.apply(Action::Mute, defaults);
        prefs.apply(Action::Mute, defaults);
        assert_eq!(prefs.gain(), 0.0);
    }

    #[test]
    fn camera_presets_preserve_rotation_and_audio_preferences() {
        let defaults = Preferences::default();
        let mut prefs = Preferences {
            volume: 50,
            muted: true,
            ..defaults
        };
        prefs.camera.rotation = 6.0;
        prefs.apply(Action::Camera(Preset::Wide), defaults);
        assert_eq!(prefs.selected_camera(Camera::default()), Some(Preset::Wide));
        assert_eq!(prefs.camera.rotation, 6.0);
        assert_eq!((prefs.volume, prefs.muted), (50, true));
        prefs.apply(Action::ResetCamera, defaults);
        assert_eq!(prefs.camera, Camera::default());
        assert_eq!((prefs.volume, prefs.muted), (50, true));
    }

    #[test]
    fn switching_views_keeps_2d_framing_and_the_3d_camera_until_reset() {
        let defaults = Preferences {
            camera: Camera { zoom: 1.6, pitch: 47., ..Camera::default() },
            ..Preferences::default()
        };
        let mut prefs = Preferences {
            expanded_overworld: true,
            camera: Camera { rotation: 2., ..defaults.camera },
            ..defaults
        };
        let previous = prefs;
        prefs.apply(Action::Toggle3d, defaults);
        assert!(prefs.view_3d);
        prefs.apply(Action::Toggle3d, defaults);
        assert_eq!(prefs, previous);
        prefs.apply(Action::Toggle3d, defaults);
        prefs.apply(Action::Reset, defaults);
        assert_eq!(prefs, defaults);
    }

    #[test]
    fn corrupt_camera_values_are_bounded_and_custom_views_are_not_mislabelled() {
        let mut prefs = Preferences {
            camera: Camera {
                zoom: f32::NAN,
                rotation: -9.0,
                pitch: f32::INFINITY,
            },
            ..Preferences::default()
        };
        prefs.sanitize();
        assert_eq!(
            prefs.camera,
            Camera {
                zoom: 1.0,
                rotation: 7.0,
                pitch: 45.0,
            }
        );
        prefs.camera = Camera {
            zoom: 2.25,
            ..Camera::default()
        };
        assert_eq!(prefs.selected_camera(Camera::default()), None);
    }
}
