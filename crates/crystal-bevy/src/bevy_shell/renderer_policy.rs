//! Graphical presentation belongs to the loaded pack, independently of the save.

use bevy::prelude::Resource;
use crystal_runtime::CrystalRuntime;

use super::startup_policy;

/// Whether this client can render the loaded runtime in 3D.
///
/// Minnesota's graphical runtime uses the same renderer across all pack
/// revisions. Only an explicitly minimal build omits the renderer.
pub fn runtime_supports_voxel_view(_runtime: &CrystalRuntime) -> bool {
    cfg!(feature = "voxel-view")
}

/// Select the pack's graphical default when no preview or player override exists.
pub fn runtime_defaults_to_voxel_view(runtime: &CrystalRuntime) -> bool {
    runtime_supports_voxel_view(runtime) && startup_policy::is_minnesota(runtime)
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RendererPolicy {
    pub(super) voxel_allowed: bool,
    pub(super) default_3d: bool,
}

impl RendererPolicy {
    pub(super) fn for_runtime(runtime: &CrystalRuntime) -> Self {
        let voxel_allowed = runtime_supports_voxel_view(runtime);
        Self {
            voxel_allowed,
            default_3d: runtime_defaults_to_voxel_view(runtime),
        }
    }

    #[cfg(any(feature = "voxel-view", test))]
    pub(super) fn initial_view(self, requested: Option<bool>) -> bool {
        self.voxel_allowed && requested.unwrap_or(self.default_3d)
    }

    #[cfg(feature = "voxel-view")]
    pub(super) fn initial_camera(
        self,
        requested: Option<(u8, i8)>,
    ) -> crystal_voxel_view::VoxelCameraControls {
        use crystal_voxel_view::VoxelCameraControls;

        match requested {
            Some((zoom, rotation)) => {
                VoxelCameraControls::new(f32::from(zoom), f32::from(rotation) * 0.5)
            }
            // A shallower orbit shows the fronts of the lakeside buildings.
            // This is a starting pose only. Stored and live poses stay exact.
            None if self.default_3d => VoxelCameraControls::with_pose(0.75, 0., 35., false),
            None => VoxelCameraControls::default(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static BROWSER_POLICY: std::cell::Cell<Option<RendererPolicy>> = const { std::cell::Cell::new(None) };
}

#[cfg(target_arch = "wasm32")]
pub(super) fn publish_browser_policy(policy: RendererPolicy) {
    BROWSER_POLICY.with(|value| value.set(Some(policy)));
}

/// Whether the loaded browser runtime has a 3D renderer.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn crystal_voxel_view_allowed() -> bool {
    BROWSER_POLICY.with(|value| value.get().is_some_and(|policy| policy.voxel_allowed))
}

/// Whether the pack defaults to 3D. The browser also uses this flag for
/// Northstar's camera and separate display preferences.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn crystal_voxel_view_default() -> bool {
    BROWSER_POLICY.with(|value| value.get().is_some_and(|policy| policy.default_3d))
}

#[cfg(test)]
mod tests {
    use super::RendererPolicy;

    #[cfg(feature = "voxel-view")]
    #[test]
    fn regional_camera_preserves_explicit_framing_and_other_regions() {
        use crystal_voxel_view::VoxelCameraControls;

        for default_3d in [true, false] {
            let policy = RendererPolicy {
                voxel_allowed: true,
                default_3d,
            };
            let camera = policy.initial_camera(None);
            assert_eq!(camera.pitch_degrees, if default_3d { 35. } else { 45. });
            assert_eq!(camera.zoom_step, if default_3d { 0.75 } else { 1. });
            assert!(!camera.first_person);
            assert_eq!(
                policy.initial_camera(Some((2, -1))),
                VoxelCameraControls::new(2., -0.5)
            );
        }
    }

    #[test]
    fn explicit_view_overrides_pack_default_within_build_capabilities() {
        for voxel_allowed in [false, true] {
            for default_3d in [false, true] {
                let policy = RendererPolicy {
                    voxel_allowed,
                    default_3d,
                };
                assert_eq!(policy.initial_view(None), voxel_allowed && default_3d);
                assert_eq!(policy.initial_view(Some(true)), voxel_allowed);
                assert!(!policy.initial_view(Some(false)));
            }
        }
    }

    #[test]
    #[ignore = "requires CRYSTAL_RENDER_TEST_PACK pointing to a completed Minnesota pack"]
    fn minnesota_external_pack_respects_renderer_availability() {
        use crystal_assets::AssetRoot;

        let path = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(std::path::PathBuf::from)
            .expect("set CRYSTAL_RENDER_TEST_PACK to a completed Minnesota pack");
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&path)
            .expect("load verified external Minnesota pack");
        let root = AssetRoot::new(path.parent().expect("pack directory").to_path_buf());
        let runtime = crystal_runtime::CrystalRuntime::from_loaded_compiled_pack(&root, loaded)
            .expect("load Minnesota runtime");
        assert!(runtime.map_ids().iter().any(|map| map == "MnWinonaHome2F"));
        let policy = RendererPolicy::for_runtime(&runtime);
        assert_eq!(policy.initial_view(None), policy.voxel_allowed);
        assert!(!policy.initial_view(Some(false)));
    }
}
