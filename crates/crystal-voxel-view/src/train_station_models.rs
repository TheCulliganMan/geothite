//! One original closed-part train prototype, decoded and cached only once.
use crate::interior_models::Model;
use std::sync::OnceLock;
// The round section and boarding opening must clear the enlarged player.
pub(crate) const HEIGHT_PIXELS: f32 = 33.0;
pub(crate) const BOARDING_CLEARANCE_PIXELS: f32 = 21.0 / 26.2 * HEIGHT_PIXELS;

/// Return the outward and sideways fractions of the shared plug-door
/// movement. The seal clears before a leaf can pass over the windows.
pub(crate) fn door_motion(amount: f32) -> (f32, f32) {
    let ease = |x: f32| {
        let t = x.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    (ease(amount / 0.25), ease((amount - 0.25) / 0.75))
}

pub(crate) fn train() -> &'static Model {
    static MODEL: OnceLock<Model> = OnceLock::new();
    MODEL.get_or_init(|| {
        Model::parse(crate::model_storage::include_model!(
            "models/train_station/magnet_train_shell.mesh.json"
        ))
        .expect("validated original Magnet Train shell")
    })
}
