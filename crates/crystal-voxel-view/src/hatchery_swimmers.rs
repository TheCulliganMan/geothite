//! Decorative aquarium fish are render-only children of the retained
//! native terrain root. No actors, collision, encounter records, AI or
//! per-frame mesh updates. The complete native tank course publishes them.
use crate::mesh::SurfaceMeshData;
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Component)]
pub(crate) struct Swim {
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
}
impl Swim {
    pub(crate) fn wire(self) -> [u32; 9] {
        [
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
        .map(f32::to_bits)
    }
    pub(crate) fn from_wire(bits: [u32; 9]) -> Result<Self, String> {
        let [x, y, z, heading, a, b, phase, rate, bob] = bits.map(f32::from_bits);
        if ![x, y, z, heading, a, b, phase, rate, bob]
            .into_iter()
            .all(f32::is_finite)
            || a <= 0.
            || b <= 0.
            || rate <= 0.
            || bob < 0.
        {
            return Err("invalid decorative aquarium swim lane".into());
        }
        Ok(Self {
            center: [x, y, z],
            heading,
            lane: [a, b],
            phase,
            rate,
            bob,
        })
    }
    pub(crate) fn resting(self) -> Transform {
        Transform::from_translation(Vec3::from_array(self.center))
            .with_rotation(Quat::from_rotation_y(-self.heading))
    }
    pub(crate) fn pose(self, time: f32, reduced: bool) -> Transform {
        if reduced {
            return self.resting();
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
    mut fish: Query<(&Swim, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    let quiet = reduced.is_some_and(|r| r.0);
    for (swim, mut transform) in &mut fish {
        let next = swim.pose(t, quiet);
        if *transform != next {
            *transform = next;
        }
    }
}
/// Offline static mesh consumers still see each decorative fish at its
/// authored resting pose rather than accidentally dropping the specimen.
pub(crate) fn append_resting(target: &mut SurfaceMeshData, spec: Specimen) {
    let Specimen {
        mesh: mut source,
        swim,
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
}
