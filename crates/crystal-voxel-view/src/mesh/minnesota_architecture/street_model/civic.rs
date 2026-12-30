//! Urban sites that use the shared Street shell and the ordinary entrance
//! reveal. Check the full lot before replacing its generic facade.

use super::super::{fair_grandstand, marais};
use super::{Facade, Front, Style};
use crate::model_storage::include_model;
use crate::regional_mesh::residents;

static FOUNDRY: Front = Front::new(
    include_model!("models/northstar_furnishings/lineshaft.glb"),
    [160., 128.],
)
.water_driven([80., 68.])
.heated(&[[18.471, 91.328, 102.897], [142.493, 107.124, 102.897]]);

static STUDIO: Front = Front::new(
    include_model!("models/northstar_furnishings/palettehouse.glb"),
    [96., 64.],
);

static MACHINE_SHOP: Front = Front::new(
    include_model!("models/northstar_furnishings/pencilgear.glb"),
    [96., 64.],
)
.water_driven([40., 42.])
.heated(&[[84.287, 46.491, 59.744]]);

static RETURNS: Front = Front::new(
    include_model!("models/northstar_furnishings/lostparcel.glb"),
    [96., 64.],
)
.heated(&[[82., 49., 58.342]]);

static SUPPER: Front = Front::new(
    include_model!("models/northstar_furnishings/souphouse.glb"),
    [96., 64.],
)
.heated(&[[13.482, 37.653, 66.272]]);

static PLAYER: Front = Front::new(
    include_model!("models/northstar_furnishings/upright.glb"),
    [160., 64.],
)
.heated(&[[142.762, 35.945, 60.38]]);

static MILLINER: Front = Front::new(
    include_model!("models/northstar_furnishings/feltbrim.glb"),
    [128., 64.],
)
.heated(&[[115.04, 39.143, 63.228]]);

static SODA_WORKS: Front = Front::new(
    include_model!("models/northstar_furnishings/sodaworks.glb"),
    [64., 64.],
)
.heated(&[[52., 48.72, 60.33]]);

static LAMP_REPAIR: Front = Front::new(
    include_model!("models/northstar_furnishings/pitlamp.glb"),
    [64., 64.],
);

static FLOUR_MILL: Front = Front::new(
    include_model!("models/northstar_furnishings/flourmill.glb"),
    [96., 128.],
)
.water_driven([30., 22.])
.heated(&[[14.299, 89.16, 98.535]]);

static HEARTBEAT: Front = Front::new(
    include_model!("models/northstar_furnishings/heartbeat.glb"),
    [96., 64.],
);

static WIND_TUNNEL: Front = Front::new(
    include_model!("models/northstar_furnishings/tailwind.glb"),
    [96., 64.],
)
.wind_driven([40., 42.]);

static COUNCIL_CHAMBERS: Front = Front::new(
    include_model!("models/northstar_furnishings/quorum.glb"),
    [96., 64.],
);

static BEACH_CLUB: Front = Front::new(
    include_model!("models/northstar_furnishings/swimclub.glb"),
    [96., 64.],
);

static LOWERTOWN_CRAFTS: Front = Front::new(
    include_model!("models/northstar_furnishings/stitched.glb"),
    [64., 64.],
)
.heated(&[[52.57, 63.29, 49.23]]);

static SURVEY_SHELTER: Front = Front::new(
    include_model!("models/northstar_furnishings/soundingcabin.glb"),
    [64., 48.],
)
.heated(&[[13.243, 51.753, 37.364]]);

static DAIRY: Front = Front::new(
    include_model!("models/northstar_furnishings/dairyexhibition.glb"),
    [192., 64.],
)
.exhibit(residents::dairy_carving);

static CHAMPION_BARN: Front = Front::new(
    include_model!("models/northstar_furnishings/championbarn.glb"),
    [160., 64.],
)
.wind_driven([80., 72.])
.exhibit(residents::barn_prize);

static GRANDSTAND: Front = Front::new(
    include_model!("models/northstar_furnishings/midwaystage.glb"),
    [224., 64.],
)
.exhibit(fair_grandstand::wheel);

static PRAIRIE_LAB: Front = Front::new(
    include_model!("models/northstar_furnishings/prairieglass.glb"),
    [64., 64.],
);

static WEAVER: Front = Front::new(
    include_model!("models/northstar_furnishings/shuttlehouse.glb"),
    [64., 64.],
)
.heated(&[[14.244, 67.316, 44.158]]);

static SEED_HOUSE: Front = Front::new(
    include_model!("models/northstar_furnishings/claypots.glb"),
    [64., 64.],
)
.heated(&[[11.877, 53.671, 48.231]]);

static CLERK_HOUSE: Front = Front::new(
    include_model!("models/northstar_furnishings/lunchtins.glb"),
    [64., 64.],
)
.heated(&[[50.386, 48.83, 50.155]]);

static HEADWATERS_GARDEN: Front = Front::new(
    include_model!("models/northstar_furnishings/nurseryhouse.glb"),
    [96., 64.],
);

static ARENA: Front = Front::new(
    include_model!("models/northstar_furnishings/quarrycup.glb"),
    [96., 64.],
);

static CAMPUS_HALL: Front = Front::new(
    include_model!("models/northstar_furnishings/bedrockhall.glb"),
    [96., 64.],
)
.clock([40., 45.841, -4.617], 7.592);

static CURRENT_GYM: Front = Front::new(
    include_model!("models/northstar_furnishings/feederhall.glb"),
    [96., 96.],
);

static DEPOT: Front = Front::new(
    include_model!("models/northstar_furnishings/rangefinder.glb"),
    [96., 64.],
);

static TOOL_LENDING: Front = Front::new(
    include_model!("models/northstar_furnishings/eastbank.glb"),
    [128., 96.],
)
.heated(&[[109.817, 50., 81.223]]);

pub(super) fn select(town: &str, door: [i32; 2], site: Facade) -> Option<&'static Front> {
    if site.double || site.west_sign {
        return None;
    }
    let drawing = (site.style, site.width, site.height, site.roof_rows, site.door);
    match (town, door, drawing) {
        ("MnRochester", [26, 17], (Style::Gym, 12, 8, 4, 4)) => Some(&HEARTBEAT),
        ("MnStCloud", [8, 27], (Style::Gym, 12, 8, 4, 4)) => Some(&WIND_TUNNEL),
        ("MnStPaul", [48, 31], (Style::Gym, 12, 8, 4, 8)) => Some(&COUNCIL_CHAMBERS),
        ("MnBrainerd", [12, 35], (Style::Gym, 12, 8, 4, 4)) => Some(&BEACH_CLUB),
        ("MnStPaul", [23, 41], (Style::Civic, 8, 8, 4, 2)) => Some(&LOWERTOWN_CRAFTS),
        ("MnBoundaryWaters", [43, 19], (Style::Timber, 8, 6, 4, 2)) => Some(&SURVEY_SHELTER),
        ("MnStateFairgrounds", [75, 51], (Style::Fair, 24, 8, 4, 2)) => Some(&DAIRY),
        ("MnStateFairgrounds", [7, 51], (Style::Fair, 20, 8, 4, 2)) => Some(&CHAMPION_BARN),
        ("MnStateFairgrounds", [11, 17], (Style::Fair, 28, 8, 4, 2)) => Some(&GRANDSTAND),
        ("MnMankato", [15, 27], (Style::Timber, 8, 8, 4, 2)) => Some(&PRAIRIE_LAB),
        ("MnMankato", [9, 27], (Style::Timber, 8, 8, 4, 2)) => Some(&WEAVER),
        ("MnMankato", [21, 27], (Style::Timber, 8, 8, 4, 2)) => Some(&SEED_HOUSE),
        ("MnBemidji", [10, 9], (Style::Gym, 12, 8, 4, 4)) => Some(&HEADWATERS_GARDEN),
        ("MnGrandMarais", _, _) => marais::select(door, site),
        ("MnGrandRapids", [21, 23], (Style::Mill, 12, 8, 4, 2)) => Some(&DEPOT),
        ("MnMankato", [10, 11], (Style::Gym, 12, 8, 4, 4)) => Some(&ARENA),
        ("MnMankato", [32, 11], (Style::Gym, 12, 8, 4, 4)) => Some(&CAMPUS_HALL),
        ("MnMinneapolis", [10, 21], (Style::Mill, 20, 16, 4, 8)) => Some(&FOUNDRY),
        ("MnMinneapolis", [19, 21], (Style::Mill, 12, 8, 4, 6)) => Some(&STUDIO),
        ("MnMinneapolis", [24, 17], (Style::Mill, 12, 8, 4, 4)) => Some(&MACHINE_SHOP),
        ("MnMinneapolis", [15, 3], (Style::Mill, 12, 8, 4, 6)) => Some(&RETURNS),
        ("MnMinneapolis", [47, 3], (Style::Mill, 12, 8, 4, 6)) => Some(&SUPPER),
        ("MnMinneapolis", [51, 3], (Style::Mill, 20, 8, 4, 2)) => Some(&PLAYER),
        ("MnMinneapolis", [77, 3], (Style::Mill, 16, 8, 4, 10)) => Some(&MILLINER),
        ("MnMinneapolis", [44, 43], (Style::Timber, 8, 8, 4, 4)) => Some(&SODA_WORKS),
        ("MnMinneapolis", [56, 43], (Style::Timber, 8, 8, 4, 4)) => Some(&LAMP_REPAIR),
        ("MnMinneapolis", [46, 35], (Style::Mill, 12, 16, 4, 8)) => Some(&FLOUR_MILL),
        ("MnMinneapolis", [64, 33], (Style::Gym, 12, 12, 4, 4)) => Some(&CURRENT_GYM),
        ("MnRochester", [7, 7], (Style::Timber, 8, 8, 4, 2)) => Some(&CLERK_HOUSE),
        ("MnStPaul", [46, 39], (Style::Civic, 16, 12, 4, 4)) => Some(&TOOL_LENDING),
        _ => None,
    }
}
