//! The river landing, Capitol Hill, Lowertown and West Seventh share
//! a small number of native lots. Match the whole plan and the door.

use super::{Facade, Front, Style};
use crate::model_storage::include_model;

static WEST_BOOKS: Front = Front::large(
    include_model!("models/northstar_furnishings/westbooks.glb"),
    [96., 96.],
    420_000,
)
.heated(&[[80.646, 54.314, 76.627]]);

static FREIGHT: Front = Front::large(
    include_model!("models/northstar_furnishings/wagonfreight.glb"),
    [128., 96.],
    350_000,
)
.heated(&[[15.439, 63.192, 74.883]]);

static TRANSIT: Front = Front::new(
    include_model!("models/northstar_furnishings/streetcar.glb"),
    [64., 64.],
)
.heated(&[[12.413, 39.708, 57.431]]);

static PEAS: Front = Front::new(
    include_model!("models/northstar_furnishings/peafence.glb"),
    [32., 32.],
);

static WEST_SEVENTH: Front = Front::new(
    include_model!("models/northstar_furnishings/seventhoven.glb"),
    [64., 32.],
)
.kitchen(&[[54.36, 18.51, 51.17]]);

static LOWERTOWN_CAFE: Front = Front::new(
    include_model!("models/northstar_furnishings/berrycafe.glb"),
    [64., 64.],
)
.kitchen(&[[51.382, 34.77, 55.09]]);

static PHOTO: Front = Front::large(
    include_model!("models/northstar_furnishings/classphoto.glb"),
    [96., 96.],
    302_000,
)
.heated(&[[14.748, 67.333, 76.12]]);

static CHART: Front = Front::large(
    include_model!("models/northstar_furnishings/mapannex.glb"),
    [128., 96.],
    480_000,
)
.heated(&[[13.42, 38.631, 80.317]]);

static ROSE: Front = Front::large(
    include_model!("models/northstar_furnishings/rosewindow.glb"),
    [128., 160.],
    710_000,
)
.heated(&[[23.522, 91.816, 111.264], [104.478, 91.816, 111.264]]);

static PHOTO_WAGON: Front = Front::new(
    include_model!("models/northstar_furnishings/wagonroad.glb"),
    [128., 96.],
);

static RIBBONS: Front = Front::large(
    include_model!("models/northstar_furnishings/firstribbon.glb"),
    [192., 96.],
    580_000,
);

static GROWERS: Front = Front::large(
    include_model!("models/northstar_furnishings/prizepumpkin.glb"),
    [160., 96.],
    500_000,
);

static CARE: Front = Front::large(
    include_model!("models/northstar_furnishings/brushbarn.glb"),
    [128., 96.],
    310_000,
);

static SUMMIT: Front = Front::large(
    include_model!("models/northstar_furnishings/sunburstclub.glb"),
    [128., 96.],
    320_000,
);

static COMMUNITY: Front = Front::large(
    include_model!("models/northstar_furnishings/warmhall.glb"),
    [160., 96.],
    480_000,
);

static WESTSIDE: Front = Front::large(
    include_model!("models/northstar_furnishings/westmural.glb"),
    [160., 96.],
    400_000,
);

static ARENA: Front = Front::large(
    include_model!("models/northstar_furnishings/brotherscup.glb"),
    [128., 96.],
    395_000,
);

static BEND: Front = Front::large(
    include_model!("models/northstar_furnishings/sandbar.glb"),
    [128., 96.],
    395_000,
);

pub(super) fn select(door: [i32; 2], site: Facade) -> Option<&'static Front> {
    match (door, site.style, site.width, site.height, site.roof_rows, site.door) {
        ([6, 35], Style::Civic, 12, 12, 4, 4) => Some(&WEST_BOOKS),
        ([60, 39], Style::Civic, 16, 12, 4, 4) => Some(&FREIGHT),
        ([57, 45], Style::Civic, 8, 8, 4, 2) => Some(&TRANSIT),
        ([15, 33], Style::Timber, 4, 4, 2, 2) => Some(&PEAS),
        ([5, 39], Style::Timber, 8, 4, 2, 2) => Some(&WEST_SEVENTH),
        ([55, 39], Style::Civic, 8, 8, 4, 2) => Some(&LOWERTOWN_CAFE),
        ([34, 9], Style::Civic, 12, 12, 4, 4) => Some(&PHOTO),
        ([38, 23], Style::Civic, 16, 12, 4, 4) => Some(&CHART),
        ([50, 11], Style::Civic, 16, 20, 4, 4) => Some(&ROSE),
        ([48, 23], Style::Civic, 16, 12, 4, 4) => Some(&PHOTO_WAGON),
        ([6, 23], Style::Civic, 24, 12, 4, 4) => Some(&RIBBONS),
        ([18, 9], Style::Civic, 20, 12, 4, 4) => Some(&GROWERS),
        ([22, 27], Style::Civic, 16, 12, 4, 4) => Some(&CARE),
        ([66, 11], Style::Civic, 16, 12, 4, 4) => Some(&SUMMIT),
        ([60, 31], Style::Civic, 20, 12, 4, 4) => Some(&COMMUNITY),
        ([18, 61], Style::Civic, 20, 12, 4, 4) => Some(&WESTSIDE),
        ([30, 61], Style::Civic, 16, 12, 4, 4) => Some(&ARENA),
        ([60, 61], Style::Civic, 16, 12, 4, 4) => Some(&BEND),
        _ => None,
    }
}
