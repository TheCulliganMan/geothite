//! Opt-in, wall-clock camera motion for the validated location renderer.
//! The fixture sends no controller inputs and never moves a world actor.
use std::{path::Path, time::Instant};

use anyhow::{Context, Result};
use bevy::prelude::*;
use crystal_voxel_view::VoxelViewSettings;

use super::TimingValidation;

pub(super) fn install(app: &mut App, directory: &Path) -> Result<()> {
    let Some(value) = std::env::var_os("CRYSTAL_MEASURE_ORBIT_SECONDS") else {
        return Ok(());
    };
    let seconds: f64 = Context::context(value.to_string_lossy().parse(), "invalid orbit period")?;
    anyhow::ensure!(
        seconds.is_finite() && seconds > 0.,
        "expected a positive orbit period"
    );
    let receipt = directory.join("camera-orbit.txt");
    app.add_systems(
        PreUpdate,
        move |timing: Res<TimingValidation>,
              mut start: Local<Option<(Instant, f32)>>,
              mut settings: ResMut<VoxelViewSettings>| {
            if timing.ready() {
                let (epoch, initial) =
                    *start.get_or_insert_with(|| (Instant::now(), settings.camera.rotation_step));
                settings.camera.rotation_step =
                    rotation(initial, epoch.elapsed().as_secs_f64(), seconds);
            }
        },
    );
    // Measure the actual view, independent of the requested camera controls.
    app.add_systems(
        Last,
        move |timing: Res<TimingValidation>,
              cameras: Query<(&Camera, &Transform), With<Camera3d>>,
              mut visited: Local<u16>,
              mut exit: MessageReader<AppExit>| {
            if !timing.ready() {
                return;
            }
            for (camera, pose) in &cameras {
                if camera.is_active {
                    *visited |= sector(*pose.forward());
                }
            }
            if exit.read().next().is_some() {
                let sectors = visited.count_ones();
                let report = format!(
                    "period_seconds={seconds}\nvisited_sectors={sectors}\ntotal_sectors=16\n"
                );
                if let Err(error) = std::fs::write(&receipt, report) {
                    eprintln!("orbit receipt failed: {error}");
                }
            }
        },
    );
    Ok(())
}

fn rotation(initial: f32, elapsed: f64, seconds: f64) -> f32 {
    (initial + (elapsed / seconds).fract() as f32 * 8.).rem_euclid(8.)
}

fn sector(direction: Vec3) -> u16 {
    let turns = direction.x.atan2(direction.z) / std::f32::consts::TAU;
    1 << ((turns.rem_euclid(1.) * 16.) as u32 % 16)
}

#[cfg(test)]
mod tests {
    use super::{rotation, sector};
    use bevy::prelude::Vec3;

    #[test]
    fn full_orbit_covers_every_sector_at_different_frame_rates() {
        for hz in [20, 60, 144] {
            let mut visited = 0;
            for frame in 0..(10 * hz) {
                let angle = rotation(7.5, f64::from(frame) / f64::from(hz), 10.)
                    * std::f32::consts::FRAC_PI_4;
                visited |= sector(Vec3::new(angle.sin(), -0.7, angle.cos()));
            }
            assert_eq!(visited, u16::MAX);
        }
        assert_eq!(rotation(7.5, 5., 10.), 3.5);
        assert_eq!(rotation(7.5, 10., 10.), 7.5);
    }
}
