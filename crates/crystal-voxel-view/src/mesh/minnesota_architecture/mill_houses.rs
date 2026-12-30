//! Minneapolis porches and upper floors. Keep the signed machine on its
//! two original squares and every entrance on its own threshold.

use super::{Facade, Front, Style};
use crate::model_storage::include_model;

static DISPATCH_HALL: Front = Front::large(
    include_model!("models/northstar_furnishings/dispatchhall.glb"),
    [96., 96.],
    310_000,
)
.heated(&[[79.552, 66.355, 71.916]])
.clock([56., 40.516, -3.713], 7.917);

static GAME_CORNER: Front = Front::new(
    include_model!("models/northstar_furnishings/cornerslate.glb"),
    [96., 64.],
).heated(&[[15.318, 39.257, 54.689]]);

static JO: Front = Front::new(
    include_model!("models/northstar_furnishings/joslanding.glb"),
    [64., 48.],
).heated(&[[52.747, 32.178, 58.963]]);

static BRIDGE: Front = Front::new(
    include_model!("models/northstar_furnishings/bridgeashlar.glb"),
    [64., 48.],
).heated(&[[12.668, 28.277, 59.338]]);

static POTTING: Front = Front::new(
    include_model!("models/northstar_furnishings/pottingporch.glb"),
    [64., 48.],
).heated(&[[51.671, 33.349, 48.289]]);

static TOOLS: Front = Front::new(
    include_model!("models/northstar_furnishings/toolwalk.glb"),
    [64., 48.],
).heated(&[[14.628, 30.977, 70.894]]);

static FAMILY: Front = Front::new(
    include_model!("models/northstar_furnishings/riversteps.glb"),
    [64., 48.],
).heated(&[[48.794, 30.326, 69.864]]);

static ARRIVAL: Front = Front::new(
    include_model!("models/northstar_furnishings/compassaisle.glb"),
    [64., 48.],
).heated(&[[51.464, 30.791, 51.698]]);

static ANGLER: Front = Front::new(
    include_model!("models/northstar_furnishings/dawnsail.glb"),
    [64., 48.],
).heated(&[[11.381, 26.459, 52.646]]);

static BOATHOUSE: Front = Front::large(
    include_model!("models/northstar_furnishings/sailingclub.glb"),
    [128., 96.],
    390_000,
).heated(&[[101.328, 61.12, 77.18]]);

pub(super) static SUNDOWN: Front = Front::new(
    include_model!("models/northstar_furnishings/sundown.glb"),
    [96., 48.],
).heated(&[[76.119, 32.327, 53.442]]);

static COURIERS: Front = Front::new(
    include_model!("models/northstar_furnishings/couriers.glb"),
    [64., 64.],
).heated(&[[12.443, 40.211, 57.446]]);

static COOP: Front = Front::new(
    include_model!("models/northstar_furnishings/supperflat.glb"),
    [64., 64.],
).heated(&[[11.787, 42.412, 62.812]]);

static NORTHEAST: Front = Front::new(
    include_model!("models/northstar_furnishings/lilacbays.glb"),
    [64., 64.],
).heated(&[[48.741, 38.624, 62.317]]);

static FOREMAN: Front = Front::new(
    include_model!("models/northstar_furnishings/rollcall.glb"),
    [64., 64.],
).heated(&[[51.489, 34.457, 60.161]]);

static CEDAR: Front = Front::new(
    include_model!("models/northstar_furnishings/cedarrow.glb"),
    [96., 64.],
).heated(&[[17.567, 45.716, 72.382]]);

static LUNCH: Front = Front::new(
    include_model!("models/northstar_furnishings/lunchpail.glb"),
    [96., 64.],
).heated(&[[74.281, 36.24, 63.742]]);

static POTTERY: Front = Front::new(
    include_model!("models/northstar_furnishings/twocups.glb"),
    [64., 32.],
).heated(&[[9.426, 19.657, 48.878]]);

pub(super) fn select(door: [i32; 2], site: Facade) -> Option<&'static Front> {
    if site.west_sign {
        return matches!(
            (door, site.style, site.width, site.height, site.roof_rows, site.door),
            ([56, 51], Style::Timber, 12, 8, 4, 8)
        )
        .then_some(&GAME_CORNER);
    }
    match (door, site.style, site.width, site.height, site.roof_rows, site.door) {
        ([25, 33], Style::Civic, 12, 12, 4, 6) => Some(&DISPATCH_HALL),
        ([23, 41], Style::Timber, 8, 6, 2, 2) => Some(&JO),
        ([25, 23], Style::Timber, 8, 6, 2, 2) => Some(&BRIDGE),
        ([5, 57], Style::Timber, 8, 6, 2, 2) => Some(&POTTING),
        ([49, 51], Style::Timber, 8, 6, 2, 2) => Some(&TOOLS),
        ([15, 11], Style::Timber, 8, 6, 2, 2) => Some(&FAMILY),
        ([43, 59], Style::Timber, 8, 6, 2, 2) => Some(&ARRIVAL),
        ([17, 29], Style::Timber, 8, 6, 2, 2) => Some(&ANGLER),
        ([9, 29], Style::Harbor, 16, 12, 4, 10) => Some(&BOATHOUSE),
        ([7, 45], Style::Timber, 12, 6, 4, 6) => Some(&SUNDOWN),
        ([76, 59], Style::Timber, 8, 8, 4, 4) => Some(&COURIERS),
        ([44, 51], Style::Timber, 8, 8, 4, 4) => Some(&COOP),
        ([74, 9], Style::Timber, 8, 8, 4, 4) => Some(&NORTHEAST),
        ([60, 45], Style::Timber, 8, 8, 4, 4) => Some(&FOREMAN),
        ([63, 51], Style::Mill, 12, 8, 4, 6) => Some(&CEDAR),
        ([71, 59], Style::Mill, 12, 8, 4, 6) => Some(&LUNCH),
        ([17, 15], Style::Timber, 8, 4, 2, 2) => Some(&POTTERY),
        _ => None,
    }
}
