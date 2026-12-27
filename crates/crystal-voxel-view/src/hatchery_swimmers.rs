//! Decorative aquarium fish and weather/optical rotors are render-only
//! children of the retained
//! native terrain root. No actors, collision, encounter records, AI or
//! per-frame mesh updates. The complete native tank course publishes them.
use crate::mesh::SurfaceMeshData;
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Fish,
    Radar,
    WindCups,
    Lighthouse,
}
impl Mode {
    fn code(self) -> u32 {
        match self {
            Self::Fish => 0,
            Self::Radar => 1,
            Self::WindCups => 2,
            Self::Lighthouse => 3,
        }
    }
    fn from_code(code: u32) -> Result<Self, String> {
        match code {
            0 => Ok(Self::Fish),
            1 => Ok(Self::Radar),
            2 => Ok(Self::WindCups),
            3 => Ok(Self::Lighthouse),
            _ => Err("unknown decorative motion profile".into()),
        }
    }
    fn velocity(self, rate: f32, precip: f32, night: bool) -> f32 {
        match self {
            // The precipitation intensity is a presentation-only ambiance
            // cue, not a claimed weather-station wind speed measurement.
            Self::Radar => rate * (1. + 0.40 * precip),
            Self::WindCups => rate * (1. + 1.65 * precip),
            Self::Lighthouse => {
                if night {
                    rate
                } else {
                    0.
                }
            }
            Self::Fish => rate,
        }
    }
}
#[derive(Component, Default)]
pub(crate) struct RotorState {
    angle: f32,
    velocity: f32,
    initialized: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Component)]
pub(crate) struct Swim {
    pub mode: Mode,
    pub center: [f32; 3],
    pub heading: f32,
    pub lane: [f32; 2],
    pub phase: f32,
    pub rate: f32,
    pub bob: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Specimen {
    pub mesh: SurfaceMeshData,
    pub swim: Swim,
    pub support: Option<[f32; 2]>,
}
impl Swim {
    pub(crate) fn wire(self) -> [u32; 10] {
        let v = [
            self.center[0],
            self.center[1],
            self.center[2],
            self.heading,
            self.lane[0],
            self.lane[1],
            self.phase,
            self.rate,
            self.bob,
        ]
        .map(f32::to_bits);
        [
            v[0],
            v[1],
            v[2],
            v[3],
            v[4],
            v[5],
            v[6],
            v[7],
            v[8],
            self.mode.code(),
        ]
    }
    pub(crate) fn from_wire(bits: [u32; 10]) -> Result<Self, String> {
        let mode = Mode::from_code(bits[9])?;
        let [x, y, z, heading, a, b, phase, rate, bob, _] = bits.map(f32::from_bits);
        if ![x, y, z, heading, a, b, phase, rate, bob]
            .into_iter()
            .all(f32::is_finite)
            || rate <= 0.
            || bob < 0.
            || (mode == Mode::Fish && (a <= 0. || b <= 0.))
            || (mode != Mode::Fish && (a != 0. || b != 0. || bob != 0.))
        {
            return Err("invalid decorative motion profile".into());
        }
        Ok(Self {
            mode,
            center: [x, y, z],
            heading,
            lane: [a, b],
            phase,
            rate,
            bob,
        })
    }
    pub(crate) fn rotor(center: [f32; 3], mode: Mode, rate: f32, phase: f32) -> Self {
        Self {
            mode,
            center,
            heading: 0.,
            lane: [0., 0.],
            phase,
            rate,
            bob: 0.,
        }
    }
    fn rotated(self, angle: f32) -> Transform {
        Transform::from_translation(Vec3::from_array(self.center))
            .with_rotation(Quat::from_rotation_y(angle))
    }
    pub(crate) fn resting(self) -> Transform {
        Transform::from_translation(Vec3::from_array(self.center))
            .with_rotation(Quat::from_rotation_y(-self.heading))
    }
    pub(crate) fn pose(self, time: f32, reduced: bool) -> Transform {
        if reduced {
            return self.resting();
        }
        if self.mode != Mode::Fish {
            return self.rotated(time * self.rate + self.phase);
        }
        // Each bounded, continuous loop turns along its actual tangent.
        // Small roll/bob gives swimming weight without mesh updates.
        let t = time * self.rate + self.phase;
        let (sin, cos) = t.sin_cos();
        let tangent = Vec2::new(-self.lane[0] * sin, self.lane[1] * cos);
        let heading = tangent.y.atan2(tangent.x);
        let p = Vec3::from_array(self.center)
            + Vec3::new(
                self.lane[0] * cos,
                self.bob * (t * 1.65).sin(),
                self.lane[1] * sin,
            );
        Transform::from_translation(p).with_rotation(
            Quat::from_rotation_y(-heading) * Quat::from_rotation_x(0.075 * (t * 2.0).sin()),
        )
    }
}
pub(super) fn register(app: &mut App) {
    app.add_systems(
        Update,
        sync.after(crate::sync_voxel_view)
            .in_set(crystal_render_api::WorldRenderSet::RenderSync),
    );
}
fn sync(
    time: Res<Time>,
    reduced: Option<Res<crate::ReducedMotion>>,
    weather: Option<Res<crystal_render_api::VisualOutdoorWeather>>,
    clock: Option<Res<crystal_render_api::VisualWorldClock>>,
    lighting: Option<Res<crystal_render_api::VisualWorldLighting>>,
    mut models: Query<(&Swim, &mut Transform, &mut RotorState)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.1);
    let quiet = reduced.is_some_and(|r| r.0);
    let precip = weather
        .as_deref()
        .and_then(|w| w.intensity)
        .map(|v| v.max_element().clamp(0., 1.))
        .unwrap_or(0.);
    let second = clock
        .as_deref()
        .and_then(|c| c.seconds_of_day())
        .map(|v| v as f32);
    let night = lighting
        .as_deref()
        .map(|l| {
            matches!(
                l,
                crystal_render_api::VisualWorldLighting::Night
                    | crystal_render_api::VisualWorldLighting::Dark
            )
        })
        .unwrap_or_else(|| second.is_some_and(|s| s > 19. * 3600. || s < 6. * 3600.));
    for (motion, mut transform, mut state) in &mut models {
        let next = if motion.mode == Mode::Fish {
            motion.pose(t, quiet)
        } else if quiet {
            motion.resting()
        } else {
            let target = motion.mode.velocity(motion.rate, precip, night);
            if !state.initialized {
                // The host's actual RTC locates the initial optic/radar
                // phase. The native frame delta keeps it fluid thereafter.
                state.angle = (second.unwrap_or(t) * motion.rate + motion.phase)
                    .rem_euclid(std::f32::consts::TAU);
                state.velocity = target;
                state.initialized = true;
            }
            state.velocity += (target - state.velocity) * (1. - (-3.5 * dt).exp());
            state.angle = (state.angle + state.velocity * dt).rem_euclid(std::f32::consts::TAU);
            motion.rotated(state.angle)
        };
        if *transform != next {
            *transform = next;
        }
    }
}
/// Fit the exported moving Blender part to the same source bounds as the
/// stationary native building. Pivot is original right-handed model space,
/// never an inferred corner or guessed road position.
pub(crate) fn append_authored_rotor(
    target: &mut crate::mesh::TerrainMeshData,
    stationary: &crate::interior_models::Model,
    rotor: &crate::interior_models::Model,
    bounds: [f32; 4],
    base: f32,
    height: f32,
    pivot: [f32; 3],
    support: [f32; 2],
    mode: Mode,
    rate: f32,
    phase: f32,
) {
    let (min, max) = stationary.source_bounds();
    let [west, east, north, south] = bounds;
    let scale = [
        (east - west) / (max[0] - min[0]),
        height / (max[1] - min[1]),
        (south - north) / (max[2] - min[2]),
    ];
    let center = [
        west + (pivot[0] - min[0]) * scale[0],
        base + (pivot[1] - min[1]) * scale[1],
        north + (pivot[2] - min[2]) * scale[2],
    ];
    let (rmin, rmax) = rotor.source_bounds();
    let mut mesh = SurfaceMeshData::default();
    rotor.append_fitted(
        &mut mesh,
        [
            rmin[0] * scale[0],
            rmax[0] * scale[0],
            rmin[2] * scale[2],
            rmax[2] * scale[2],
        ],
        rmin[1] * scale[1],
        (rmax[1] - rmin[1]) * scale[1],
    );
    target.hatchery_swimmers.push(Specimen {
        mesh,
        swim: Swim::rotor(center, mode, rate, phase),
        support: Some(support),
    });
}
/// Offline static mesh consumers still see each decorative fish at its
/// authored resting pose rather than accidentally dropping the specimen.
pub(crate) fn append_resting(target: &mut SurfaceMeshData, spec: Specimen) {
    let Specimen {
        mesh: mut source,
        swim,
        ..
    } = spec;
    let pose = swim.resting();
    for p in &mut source.positions {
        *p = (pose.rotation * Vec3::from_array(*p) + pose.translation).to_array();
    }
    for n in &mut source.normals {
        *n = (pose.rotation * Vec3::from_array(*n)).to_array();
    }
    let base = target.positions.len() as u32;
    target.positions.append(&mut source.positions);
    target.normals.append(&mut source.normals);
    target.uvs.append(&mut source.uvs);
    target.colors.append(&mut source.colors);
    target
        .indices
        .extend(source.indices.into_iter().map(|i| i + base));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn specimen_loop_continuous_bounded_and_reduced_motion_static() {
        let swim = Swim {
            mode: Mode::Fish,
            center: [25., 12., 33.],
            heading: 0.4,
            lane: [3.2, 1.7],
            phase: 0.3,
            rate: 0.55,
            bob: 0.3,
        };
        let mut last = swim.pose(0., false);
        for step in 1..1200 {
            let t = step as f32 / 60.;
            let next = swim.pose(t, false);
            assert!(
                (next.translation.x - 25.).abs() <= 3.201
                    && (next.translation.z - 33.).abs() <= 1.701
                    && (next.translation.y - 12.).abs() <= 0.301
            );
            assert!(last.translation.distance(next.translation) < 0.1);
            assert!(last.rotation.dot(next.rotation).abs() > 0.98);
            assert_eq!(swim.pose(t, true), swim.resting());
            last = next;
        }
        assert_ne!(swim.pose(0., false), swim.pose(2., false));
    }
    #[test]
    fn rotor_profiles_follow_weather_and_night_without_moving_the_socket() {
        let radar = Swim::rotor([4., 9., 7.], Mode::Radar, 0.4, 0.6);
        let cups = Swim::rotor([3., 12., 6.], Mode::WindCups, 1.4, 1.1);
        let optics = Swim::rotor([8., 18., 5.], Mode::Lighthouse, 0.44, 0.3);
        for rotor in [radar, cups, optics] {
            assert_eq!(Swim::from_wire(rotor.wire()).unwrap(), rotor);
            assert_eq!(
                rotor.pose(0., false).translation,
                rotor.pose(20., false).translation
            );
            assert_ne!(
                rotor.pose(0., false).rotation,
                rotor.pose(2., false).rotation
            );
            assert_eq!(rotor.pose(20., true), rotor.resting());
        }
        assert!(Mode::Radar.velocity(0.4, 1., true) > Mode::Radar.velocity(0.4, 0., true));
        assert!(
            Mode::WindCups.velocity(1.4, 1., true) > 2. * Mode::WindCups.velocity(1.4, 0., true)
        );
        assert_eq!(Mode::Lighthouse.velocity(0.44, 1., false), 0.);
        assert_eq!(Mode::Lighthouse.velocity(0.44, 0., true), 0.44);
        let mut invalid = radar.wire();
        invalid[9] = 99;
        assert!(Swim::from_wire(invalid).is_err());
    }
}
