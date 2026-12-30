//! Furniture on occupied source drawings. The camera can remove a cabinet
//! while the matching floor stays down. The original footprint and interaction
//! remain owned by the map, even when the cabinet has an open base.
use std::sync::OnceLock;

use bevy::math::{Quat, Vec2, Vec3};
use crystal_render_api::timber::Quilt;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_top};
use crate::model_storage::{include_model, pieces};
use crate::scenery_finish::{ATLAS_LIGHT_UV, ATLAS_SCOPE_UV, ATLAS_VIEW_UV};

mod exhibits;
mod farm;
mod shop;
mod stations;

pub(super) use exhibits::Exhibit;
pub(super) use shop::Stand;

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Suite {
    Needleroom,
    Rippletops,
    PineCamp,
    Castworks,
    Shorecast,
    MillTable,
    Sunporch,
    Labhouse,
    Bluffshop,
    Skywatch,
    Quiltworks,
    Quilthouse,
    Netmender,
    Liftworks,
    Switchhouse,
    Bridgehouse,
    Orbits,
    Imprint,
    TwinPaddles,
    BerryGlass,
    TrailCafe,
    PineTower,
    FinishLine,
    SouthQuilt,
    WillowCreel,
    NorthCrown,
    RiverInn,
    Cooperation,
    CarryTrail,
    BookVault,
    ArenaClub,
    DownBeat,
    StockPot,
    SeedTray,
    GiltEdge,
    SilkScreen,
    SandBar,
    Coffeehouse,
    Breadpan,
    Warming,
    Tackleshop,
    Riverside,
    Readingroom,
    Waterwheel,
    Sashmill,
    Canoehouse,
    Aquaculture,
    Broodhouse,
    Meridian,
    Surveyhouse,
    GrainExchange,
    Elevator,
    Quatrefoil,
    Finials,
    Turret,
    Gables,
    Deckgear,
    Deckhouse,
    Oreboat,
    Boatworks,
    Pontoon,
    Lakewalk,
    PublicPier,
    Toolhouse,
    Waterworks,
    Timberfolk,
    Logsled,
    Nelson,
    Squareseals,
    Oreprints,
    Frostprint,
    Pathflowers,
    Steelspan,
    Keelson,
    Pierhead,
    Headland,
    Breakwater,
    Watchroom,
    Pilotage,
    Keeper,
    ShoreGlass,
    Optics,
    Brasswork,
    Binnacle,
    Fresnel,
    Crossweave,
    Checkpoints,
    Watchposts,
    Gatehouse,
    CrossingDesk,
    PortageRack,
    TallTimber,
    Headwaters,
    ResponseKit,
    Barometer,
    SurveySeal,
    Watersheds,
    GearLockers,
    Annex,
    SurveyWall,
    Laboratory,
    FieldTables,
    Incubator,
    Limnology,
    Aquarium,
    Riverbed,
    QuarryShed,
    Engravers,
    Sawhouse,
    Granite,
    Manifest,
    Weighhouse,
    LetterSort,
    Parcels,
    RareBooks,
    Bindery,
    CallCounter,
    ClinicTrim,
    FirstAid,
    Pharmacy,
    Monitors,
    Recovery,
    HealthDesk,
    Waiting,
    Vitreous,
    Reception,
    Treatment,
    Outfit,
    Directory,
    ShopMarks,
    RetailWall,
    Returns,
    Sailing,
    Ports,
    Islands,
    Merchants,
    Specials,
    Chemist,
    Bakery,
    Sundries,
    Portage,
    ShopFloor,
    Provisions,
    DryGoods,
    Checkout,
    Eaves,
    LoftBeds,
    Vault,
    Marquetry,
    Cookbooks,
    Supper,
    Galley,
    Hearth,
    Parlor,
    Midway,
    Cardroom,
    Pressroom,
    Recital,
    Exhibits,
    Fairday,
    Stationery,
    BenchTools,
    FieldKit,
    Outfitter,
    CityViews,
    LandViews,
    RiverViews,
    LakeViews,
    Casements,
    Sewing,
    Pantry,
    Florist,
    Study,
    Library,
    Kiln,
    Stoneware,
    Cabinetry,
    Panelling,
    Worktops,
    Revival,
    Farmtables,
    Heirlooms,
    Homestead,
    Loft,
    Kitchen,
    Plaques,
}

/// Carry the same grip, crank and float from the shop into a field cast.
pub(crate) fn shorecast() -> Option<&'static pieces::Collection> {
    Suite::Shorecast.collection()
}

impl Suite {
    fn collection(self) -> Option<&'static pieces::Collection> {
        static NEEDLEROOM: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RIPPLETOPS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PINECAMP: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CASTWORKS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SHORECAST: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static MILLTABLE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SUNPORCH: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LABHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BLUFFSHOP: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SKYWATCH: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static QUILTWORKS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static QUILTHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static NETMENDER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LIFTWORKS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SWITCHHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BRIDGEHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static ORBITS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static IMPRINT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static TWIN_PADDLES: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BERRY_GLASS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static TRAIL_CAFE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PINE_TOWER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static FINISH_LINE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SOUTH_QUILT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static WILLOW_CREEL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static NORTH_CROWN: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RIVER_INN: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static COOPERATION: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CARRY_TRAIL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BOOK_VAULT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static ARENA_CLUB: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static DOWN_BEAT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static STOCK_POT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SEED_TRAY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static GILT_EDGE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SILK_SCREEN: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SAND_BAR: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static COFFEEHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BREADPAN: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static WARMING: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static TACKLESHOP: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RIVERSIDE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static READINGROOM: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static WATERWHEEL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SASHMILL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CANOEHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static AQUACULTURE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BROODHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static MERIDIAN: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SURVEYHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static GRAINEXCHANGE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static ELEVATOR: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static QUATREFOIL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static FINIALS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static TURRET: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static GABLES: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static DECKGEAR: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static DECKHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static OREBOAT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BOATWORKS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PUBLIC_PIER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PONTOON: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LAKEWALK: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static TOOLHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static WATERWORKS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static TIMBERFOLK: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LOGSLED: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static NELSON: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SQUARESEALS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static OREPRINTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static FROSTPRINT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PATHFLOWERS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static STEELSPAN: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static KEELSON: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PIERHEAD: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static HEADLAND: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BREAKWATER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static WATCHROOM: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PILOTAGE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static KEEPER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SHOREGLASS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static OPTICS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BRASSWORK: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BINNACLE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static FRESNEL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CROSSWEAVE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CHECKPOINTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static WATCHPOSTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static GATEHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CROSSINGDESK: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PORTAGERACK: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static TALLTIMBER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static HEADWATERS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RESPONSEKIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BAROMETER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SURVEYSEAL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static WATERSHEDS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static GEARLOCKERS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static ANNEX: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SURVEYWALL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LABORATORY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static FIELDTABLES: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static INCUBATOR: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LIMNOLOGY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static AQUARIUM: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RIVERBED: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static QUARRYSHED: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static ENGRAVERS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SAWHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static GRANITE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static MANIFEST: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static WEIGHHOUSE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LETTERSORT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PARCELS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RAREBOOKS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BINDERY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CALLCOUNTER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CLINICTRIM: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static FIRSTAID: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PHARMACY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static MONITORS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RECOVERY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static HEALTHDESK: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static WAITING: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static VITREOUS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RECEPTION: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static TREATMENT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static OUTFIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static DIRECTORY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SHOPMARKS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RETAILWALL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RETURNS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SAILING: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PORTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static ISLANDS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static MERCHANTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SPECIALS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CHEMIST: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BAKERY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SUNDRIES: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PORTAGE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SHOPFLOOR: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PROVISIONS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static DRYGOODS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CHECKOUT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static EAVES: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LOFTBEDS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static VAULT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static MARQUETRY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static COOKBOOKS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SUPPER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static GALLEY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static HEARTH: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PARLOR: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static MIDWAY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CARDROOM: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PRESSROOM: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RECITAL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static EXHIBITS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static FAIRDAY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static STATIONERY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static BENCHTOOLS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static FIELDKIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static OUTFITTER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CITYVIEWS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LANDVIEWS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static RIVERVIEWS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LAKEVIEWS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CASEMENTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SEWING: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PANTRY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static FLORIST: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static STUDY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LIBRARY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static KILN: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static STONEWARE: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CABINETRY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PANELLING: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static WORKTOPS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static REVIVAL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static FARMTABLES: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static HEIRLOOMS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static HOMESTEAD: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static LOFT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static KITCHEN: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static PLAQUES: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        match self {
            Self::Needleroom => NEEDLEROOM.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/needleroom.glb"), 78_000)
            }).as_ref(),
            Self::Rippletops => RIPPLETOPS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/rippletops.glb"), 95_000)
            }).as_ref(),
            Self::PineCamp => PINECAMP.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/pinecamp.glb"), 128_000)
            }).as_ref(),
            Self::Castworks => CASTWORKS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/castworks.glb"), 104_000)
            }).as_ref(),
            Self::Shorecast => SHORECAST.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/shorecast.glb"), 42_000)
            }).as_ref(),
            Self::MillTable => MILLTABLE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/milltable.glb"), 150_000)
            }).as_ref(),
            Self::Sunporch => SUNPORCH.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/sunporch.glb"), 196_000, [64., 64.])
            }).as_ref(),
            Self::Labhouse => LABHOUSE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/labhouse.glb"), 180_000, [96., 64.])
            }).as_ref(),
            Self::Bluffshop => BLUFFSHOP.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/bluffshop.glb"), 164_000, [64., 64.])
            }).as_ref(),
            Self::Skywatch => SKYWATCH.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/skywatch.glb"), 175_000, [64., 64.])
            }).as_ref(),
            Self::Quiltworks => QUILTWORKS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/quiltworks.glb"), 76_000)
            }).as_ref(),
            Self::Quilthouse => QUILTHOUSE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/quilthouse.glb"), 156_000, [64., 64.])
            }).as_ref(),
            Self::Netmender => NETMENDER.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/netmender.glb"), 160_000, [64., 64.])
            }).as_ref(),
            Self::Liftworks => LIFTWORKS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/liftworks.glb"), 155_000)
            }).as_ref(),
            Self::Switchhouse => SWITCHHOUSE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/switchhouse.glb"), 154_000)
            }).as_ref(),
            Self::Bridgehouse => BRIDGEHOUSE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/bridgehouse.glb"), 140_000)
            }).as_ref(),
            Self::Orbits => ORBITS.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/orbits.glb"), 92_000, [64., 64.])
            }).as_ref(),
            Self::Imprint => IMPRINT.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/imprint.glb"), 92_000, [64., 64.])
            }).as_ref(),
            Self::TwinPaddles => TWIN_PADDLES.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/twinpaddles.glb"), 87_000, [64., 64.])
            }).as_ref(),
            Self::BerryGlass => BERRY_GLASS.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/berryglass.glb"), 87_000, [64., 64.])
            }).as_ref(),
            Self::TrailCafe => TRAIL_CAFE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/trailcafe.glb"), 87_000, [64., 64.])
            }).as_ref(),
            Self::PineTower => PINE_TOWER.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/pinetower.glb"), 87_000, [64., 64.])
            }).as_ref(),
            Self::FinishLine => FINISH_LINE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/finishline.glb"), 87_000, [64., 64.])
            }).as_ref(),
            Self::SouthQuilt => SOUTH_QUILT.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/southquilt.glb"), 87_000, [64., 64.])
            }).as_ref(),
            Self::WillowCreel => WILLOW_CREEL.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/willowcreel.glb"), 87_000, [64., 64.])
            }).as_ref(),
            Self::NorthCrown => NORTH_CROWN.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/northcrown.glb"), 208_000, [128., 96.])
            }).as_ref(),
            Self::RiverInn => RIVER_INN.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/riverinn.glb"), 280_000, [128., 96.])
            }).as_ref(),
            Self::Cooperation => COOPERATION.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/cooperation.glb"), 120_000, [96., 64.])
            }).as_ref(),
            Self::CarryTrail => CARRY_TRAIL.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/carrytrail.glb"), 120_000, [96., 64.])
            }).as_ref(),
            Self::BookVault => BOOK_VAULT.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/bookvault.glb"), 235_000, [160., 128.])
            }).as_ref(),
            Self::ArenaClub => ARENA_CLUB.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/arenaclub.glb"), 245_000, [160., 128.])
            }).as_ref(),
            Self::DownBeat => DOWN_BEAT.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/downbeat.glb"), 193_000, [128., 96.])
            }).as_ref(),
            Self::StockPot => STOCK_POT.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/stockpot.glb"), 192_000, [128., 96.])
            }).as_ref(),
            Self::SeedTray => SEED_TRAY.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/seedtray.glb"), 97_000, [64., 64.])
            }).as_ref(),
            Self::GiltEdge => GILT_EDGE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/giltedge.glb"), 86_000, [64., 64.])
            }).as_ref(),
            Self::SilkScreen => SILK_SCREEN.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/silkscreen.glb"), 91_000, [64., 64.])
            }).as_ref(),
            Self::SandBar => SAND_BAR.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/sandbar.glb"), 83_000, [64., 64.])
            }).as_ref(),
            Self::Coffeehouse => COFFEEHOUSE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/coffeehouse.glb"), 325_000, [96., 64.])
            }).as_ref(),
            Self::Breadpan => BREADPAN.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/breadpan.glb"), 87_000)
            }).as_ref(),
            Self::Warming => WARMING.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/warming.glb"), 270_000, [64., 64.])
            }).as_ref(),
            Self::Tackleshop => TACKLESHOP.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/tackleshop.glb"), 205_000, [64., 64.])
            }).as_ref(),
            Self::Riverside => RIVERSIDE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/riverside.glb"), 220_000, [64., 64.])
            }).as_ref(),
            Self::Readingroom => READINGROOM.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/readingroom.glb"), 190_000, [64., 64.])
            }).as_ref(),
            Self::Waterwheel => WATERWHEEL.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/waterwheel.glb"), 190_000)
            }).as_ref(),
            Self::Sashmill => SASHMILL.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/sashmill.glb"), 295_000, [128., 96.])
            }).as_ref(),
            Self::Canoehouse => CANOEHOUSE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/canoehouse.glb"), 219_000, [96., 64.])
            }).as_ref(),
            Self::Aquaculture => AQUACULTURE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/aquaculture.glb"), 145_000)
            }).as_ref(),
            Self::Broodhouse => BROODHOUSE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/broodhouse.glb"), 285_000, [128., 96.])
            }).as_ref(),
            Self::Meridian => MERIDIAN.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/meridian.glb"), 190_000)
            }).as_ref(),
            Self::Surveyhouse => SURVEYHOUSE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/surveyhouse.glb"), 218_000, [128., 96.])
            }).as_ref(),
            Self::GrainExchange => GRAINEXCHANGE.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/grainexchange.glb"), 248_000, [160., 96.])
            }).as_ref(),
            Self::Elevator => ELEVATOR.get_or_init(|| {
                pieces::street(include_model!("models/northstar_furnishings/elevator.glb"), 204_000, [160., 96.])
            }).as_ref(),
            Self::Quatrefoil => QUATREFOIL.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/quatrefoil.glb"), 314_000)
            }).as_ref(),
            Self::Finials => FINIALS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/finials.glb"), 66_000)
            }).as_ref(),
            Self::Turret => TURRET.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/turret.glb"), 346_000)
            }).as_ref(),
            Self::Gables => GABLES.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/gables.glb"), 352_000)
            }).as_ref(),
            Self::Deckgear => DECKGEAR.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/deckgear.glb"), 292_000)
            }).as_ref(),
            Self::Deckhouse => DECKHOUSE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/deckhouse.glb"), 436_000)
            }).as_ref(),
            Self::Oreboat => OREBOAT.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/oreboat.glb"), 302_000)
            }).as_ref(),
            Self::Boatworks => BOATWORKS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/boatworks.glb"), 161_000)
            }).as_ref(),
            Self::Lakewalk => LAKEWALK.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/lakewalk.glb"), 70_000)
            }).as_ref(),
            Self::PublicPier => PUBLIC_PIER.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/public-piers.glb"), 135_000)
            }).as_ref(),
            Self::Pontoon => PONTOON.get_or_init(|| {
                // The six current authenticated deck nodes total 225,084
                // triangle indices; retain a tight kit-local import bound.
                pieces::read(include_model!("models/northstar_furnishings/pontoon.glb"), 230_000)
            }).as_ref(),
            Self::Toolhouse => TOOLHOUSE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/toolhouse.glb"), 319_000)
            }).as_ref(),
            Self::Waterworks => WATERWORKS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/waterworks.glb"), 298_000)
            }).as_ref(),
            Self::Timberfolk => TIMBERFOLK.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/timberfolk.glb"), 387_000)
            }).as_ref(),
            Self::Logsled => LOGSLED.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/logsled.glb"), 301_000)
            }).as_ref(),
            Self::Nelson => NELSON.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/nelson.glb"), 363_000)
            }).as_ref(),
            Self::Squareseals => SQUARESEALS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/squareseals.glb"), 155_000)
            }).as_ref(),
            Self::Oreprints => OREPRINTS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/oreprints.glb"), 118_000)
            }).as_ref(),
            Self::Frostprint => FROSTPRINT.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/frostprint.glb"), 122_000)
            }).as_ref(),
            Self::Pathflowers => PATHFLOWERS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/pathflowers.glb"), 185_000)
            }).as_ref(),
            Self::Steelspan => STEELSPAN.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/steelspan.glb"), 210_000)
            }).as_ref(),
            Self::Keelson => KEELSON.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/keelson.glb"), 185_000)
            }).as_ref(),
            Self::Pierhead => PIERHEAD.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/pierhead.glb"), 380_000)
            }).as_ref(),
            Self::Headland => HEADLAND.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/headland.glb"), 390_000)
            }).as_ref(),
            Self::Breakwater => BREAKWATER.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/breakwater.glb"), 137_000)
            }).as_ref(),
            Self::Watchroom => WATCHROOM.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/watchroom.glb"), 197_000)
            }).as_ref(),
            Self::Pilotage => PILOTAGE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/pilotage.glb"), 155_000)
            }).as_ref(),
            Self::Keeper => KEEPER.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/keeper.glb"), 192_000)
            }).as_ref(),
            Self::ShoreGlass => SHOREGLASS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/shoreglass.glb"), 342_000)
            }).as_ref(),
            Self::Optics => OPTICS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/optics.glb"), 212_000)
            }).as_ref(),
            Self::Brasswork => BRASSWORK.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/brasswork.glb"), 191_000)
            }).as_ref(),
            Self::Binnacle => BINNACLE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/binnacle.glb"), 245_000)
            }).as_ref(),
            Self::Fresnel => FRESNEL.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/fresnel.glb"), 238_000)
            }).as_ref(),
            Self::Crossweave => CROSSWEAVE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/crossweave.glb"), 48_000)
            }).as_ref(),
            Self::Checkpoints => CHECKPOINTS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/checkpoints.glb"), 139_000)
            }).as_ref(),
            Self::Watchposts => WATCHPOSTS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/watchposts.glb"), 164_000)
            }).as_ref(),
            Self::Gatehouse => GATEHOUSE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/gatehouse.glb"), 79_000)
            }).as_ref(),
            Self::CrossingDesk => CROSSINGDESK.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/crossingdesk.glb"), 116_000)
            }).as_ref(),
            Self::PortageRack => PORTAGERACK.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/portagerack.glb"), 76_000)
            }).as_ref(),
            Self::TallTimber => TALLTIMBER.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/talltimber.glb"), 40_000)
            }).as_ref(),
            Self::Headwaters => HEADWATERS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/headwaters.glb"), 46_000)
            }).as_ref(),
            Self::ResponseKit => RESPONSEKIT.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/responsekit.glb"), 155_000)
            }).as_ref(),
            Self::Barometer => BAROMETER.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/barometer.glb"), 75_000)
            }).as_ref(),
            Self::SurveySeal => SURVEYSEAL.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/surveyseal.glb"), 7_500)
            }).as_ref(),
            Self::Watersheds => WATERSHEDS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/watersheds.glb"), 148_000)
            }).as_ref(),
            Self::GearLockers => GEARLOCKERS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/gearlockers.glb"), 236_000)
            }).as_ref(),
            Self::Annex => ANNEX.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/annex.glb"), 248_000)
            }).as_ref(),
            Self::SurveyWall => SURVEYWALL.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/surveywall.glb"), 308_000)
            }).as_ref(),
            Self::Laboratory => LABORATORY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/laboratory.glb"), 230_000)
            }).as_ref(),
            Self::FieldTables => FIELDTABLES.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/fieldtables.glb"), 220_000)
            }).as_ref(),
            Self::Incubator => INCUBATOR.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/incubator.glb"), 266_000)
            }).as_ref(),
            Self::Limnology => LIMNOLOGY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/limnology.glb"), 286_000)
            }).as_ref(),
            Self::Aquarium => AQUARIUM.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/aquarium.glb"), 218_000)
            }).as_ref(),
            Self::Riverbed => RIVERBED.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/riverbed.glb"), 375_000)
            }).as_ref(),
            Self::QuarryShed => QUARRYSHED.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/quarryshed.glb"), 182_000)
            }).as_ref(),
            Self::Engravers => ENGRAVERS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/engravers.glb"), 136_000)
            }).as_ref(),
            Self::Sawhouse => SAWHOUSE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/sawhouse.glb"), 147_000)
            }).as_ref(),
            Self::Granite => GRANITE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/granite.glb"), 165_000)
            }).as_ref(),
            Self::Manifest => MANIFEST.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/manifest.glb"), 195_000)
            }).as_ref(),
            Self::Weighhouse => WEIGHHOUSE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/weighhouse.glb"), 135_000)
            }).as_ref(),
            Self::LetterSort => LETTERSORT.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/lettersort.glb"), 178_000)
            }).as_ref(),
            Self::Parcels => PARCELS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/parcels.glb"), 180_000)
            }).as_ref(),
            Self::RareBooks => RAREBOOKS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/rarebooks.glb"), 147_000)
            }).as_ref(),
            Self::Bindery => BINDERY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/bindery.glb"), 136_000)
            }).as_ref(),
            Self::CallCounter => CALLCOUNTER.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/callcounter.glb"), 83_000)
            }).as_ref(),
            Self::ClinicTrim => CLINICTRIM.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/clinictrim.glb"), 14_000)
            }).as_ref(),
            Self::FirstAid => FIRSTAID.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/firstaid.glb"), 112_000)
            }).as_ref(),
            Self::Pharmacy => PHARMACY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/pharmacy.glb"), 88_000)
            }).as_ref(),
            Self::Monitors => MONITORS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/monitors.glb"), 70_000)
            }).as_ref(),
            Self::Recovery => RECOVERY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/recovery.glb"), 92_000)
            }).as_ref(),
            Self::HealthDesk => HEALTHDESK.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/healthdesk.glb"), 125_000)
            }).as_ref(),
            Self::Waiting => WAITING.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/waiting.glb"), 146_000)
            }).as_ref(),
            Self::Vitreous => VITREOUS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/vitreous.glb"), 119_000)
            }).as_ref(),
            Self::Reception => RECEPTION.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/reception.glb"), 98_000)
            }).as_ref(),
            Self::Treatment => TREATMENT.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/treatment.glb"), 124_000)
            }).as_ref(),
            Self::Outfit => OUTFIT.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/outfit.glb"), 165_000)
            }).as_ref(),
            Self::Directory => DIRECTORY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/directory.glb"), 137_000)
            }).as_ref(),
            Self::ShopMarks => SHOPMARKS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/shopmarks.glb"), 47_000)
            }).as_ref(),
            Self::RetailWall => RETAILWALL.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/retailwall.glb"), 78_000)
            }).as_ref(),
            Self::Returns => RETURNS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/returns.glb"), 55_000)
            }).as_ref(),
            Self::Sailing => SAILING.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/sailing.glb"), 75_000)
            }).as_ref(),
            Self::Ports => PORTS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/ports.glb"), 120_000)
            }).as_ref(),
            Self::Islands => ISLANDS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/islands.glb"), 78_000)
            }).as_ref(),
            Self::Merchants => MERCHANTS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/merchants.glb"), 85_000)
            }).as_ref(),
            Self::Specials => SPECIALS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/specials.glb"), 70_000)
            }).as_ref(),
            Self::Chemist => CHEMIST.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/chemist.glb"), 77_000)
            }).as_ref(),
            Self::Bakery => BAKERY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/bakery.glb"), 105_000)
            }).as_ref(),
            Self::Sundries => SUNDRIES.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/sundries.glb"), 65_000)
            }).as_ref(),
            Self::Portage => PORTAGE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/portage.glb"), 95_000)
            }).as_ref(),
            Self::ShopFloor => SHOPFLOOR.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/shopfloor.glb"), 155_000)
            }).as_ref(),
            Self::Provisions => PROVISIONS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/provisions.glb"), 90_000)
            }).as_ref(),
            Self::DryGoods => DRYGOODS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/drygoods.glb"), 90_000)
            }).as_ref(),
            Self::Checkout => CHECKOUT.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/checkout.glb"), 125_000)
            }).as_ref(),
            Self::Eaves => EAVES.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/eaves.glb"), 231_000)
            }).as_ref(),
            Self::LoftBeds => LOFTBEDS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/loftbeds.glb"), 104_000)
            }).as_ref(),
            Self::Vault => VAULT.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/vault.glb"), 164_000)
            }).as_ref(),
            Self::Marquetry => MARQUETRY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/marquetry.glb"), 151_000)
            }).as_ref(),
            Self::Cookbooks => COOKBOOKS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/cookbooks.glb"), 144_000)
            }).as_ref(),
            Self::Supper => SUPPER.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/supper.glb"), 151_000)
            }).as_ref(),
            Self::Galley => GALLEY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/galley.glb"), 165_000)
            }).as_ref(),
            Self::Hearth => HEARTH.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/hearth.glb"), 144_000)
            }).as_ref(),
            Self::Parlor => PARLOR.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/parlor.glb"), 176_000)
            }).as_ref(),
            Self::Midway => MIDWAY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/midway.glb"), 150_000)
            }).as_ref(),
            Self::Cardroom => CARDROOM.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/cardroom.glb"), 168_000)
            }).as_ref(),
            Self::Pressroom => PRESSROOM.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/pressroom.glb"), 210_000)
            }).as_ref(),
            Self::Recital => RECITAL.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/recital.glb"), 225_000)
            }).as_ref(),
            Self::Exhibits => EXHIBITS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/exhibits.glb"), 125_000)
            }).as_ref(),
            Self::Fairday => FAIRDAY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/fairday.glb"), 175_000)
            }).as_ref(),
            Self::Stationery => STATIONERY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/stationery.glb"), 130_000)
            }).as_ref(),
            Self::BenchTools => BENCHTOOLS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/benchtools.glb"), 189_000)
            }).as_ref(),
            Self::FieldKit => FIELDKIT.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/fieldkit.glb"), 159_000)
            }).as_ref(),
            Self::Outfitter => OUTFITTER.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/outfitter.glb"), 165_000)
            }).as_ref(),
            Self::CityViews => CITYVIEWS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/cityviews.glb"), 324_000)
            }).as_ref(),
            Self::LandViews => LANDVIEWS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/landviews.glb"), 298_000)
            }).as_ref(),
            Self::RiverViews => RIVERVIEWS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/riverviews.glb"), 328_000)
            }).as_ref(),
            Self::LakeViews => LAKEVIEWS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/lakeviews.glb"), 316_000)
            }).as_ref(),
            Self::Casements => CASEMENTS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/casements.glb"), 127_000)
            }).as_ref(),
            Self::Sewing => SEWING.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/sewing.glb"), 189_000)
            }).as_ref(),
            Self::Pantry => PANTRY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/pantry.glb"), 291_000)
            }).as_ref(),
            Self::Florist => FLORIST.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/florist.glb"), 296_000)
            }).as_ref(),
            Self::Study => STUDY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/study.glb"), 204_000)
            }).as_ref(),
            Self::Library => LIBRARY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/library.glb"), 310_000)
            }).as_ref(),
            Self::Kiln => KILN.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/kiln.glb"), 234_000)
            }).as_ref(),
            Self::Stoneware => STONEWARE.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/stoneware.glb"), 232_000)
            }).as_ref(),
            Self::Cabinetry => CABINETRY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/cabinetry.glb"), 185_000)
            }).as_ref(),
            Self::Panelling => PANELLING.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/panelling.glb"), 130_000)
            }).as_ref(),
            Self::Worktops => WORKTOPS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/worktops.glb"), 274_000)
            }).as_ref(),
            Self::Revival => REVIVAL.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/revival.glb"), 323_000)
            }).as_ref(),
            Self::Farmtables => FARMTABLES.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/farmtables.glb"), 235_000)
            }).as_ref(),
            Self::Heirlooms => HEIRLOOMS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/heirlooms.glb"), 168_000)
            }).as_ref(),
            Self::Homestead => HOMESTEAD.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/homestead.glb"), 220_000)
            }).as_ref(),
            Self::Loft => LOFT.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/loft.glb"), 176_000)
            }).as_ref(),
            Self::Kitchen => KITCHEN.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/kitchen.glb"), 240_000)
            }).as_ref(),
            Self::Plaques => PLAQUES.get_or_init(|| {
                pieces::read(include_model!("models/northstar_furnishings/plaques.glb"), 215_000)
            }).as_ref(),
        }
    }

    pub(super) fn piece(self, node: &str) -> Option<&'static pieces::Piece> {
        self.collection()?.get(node)
    }

    pub(super) fn has(self, node: &str) -> bool {
        self.piece(node).is_some()
    }

    pub(super) fn view(
        self, out: &mut SurfaceMeshData, name: &str, at: Vec3, unit: Vec3, turn: Quat,
    ) {
        if let Some(piece) = self.collection().and_then(|scene| scene.get(name)) {
            piece.append(out, at, unit, turn, |_, n, pigment, light| {
                let cast = 0.86 + 0.14 * n.dot(Vec3::new(-0.46, 0.58, 0.68));
                (pigment * cast, [ATLAS_VIEW_UV[0], light.max_element().min(1.)])
            });
        }
    }

    pub(super) fn attach(
        self,
        out: &mut SurfaceMeshData,
        node: &str,
        at: Vec3,
        scale: Vec3,
        turn: Quat,
    ) -> bool {
        let Some(piece) = self.piece(node) else {
            return false;
        };
        if matches!(self, Self::Waterwheel) && matches!(node, "Wheel" | "Tailwater" | "Spray") {
            piece.append(out, at, scale, turn, |local, _, ink, _| {
                let p = local / scale;
                if node == "Tailwater" {
                    // Leave the trough fixed. Streaks follow the lip and the drop.
                    let phase = (p.x + p.y) * 1.09 - p.z * 0.66;
                    return (ink, [86_750., phase]);
                }
                let lever = Vec3::new(p.x - 100., 0., p.y - 21.5);
                let tag = if node == "Wheel" { 86_749. } else { 86_751. };
                (ink, crate::scenery_finish::rotor(tag, lever))
            });
            return true;
        }
        if matches!(self, Self::Meridian) && node.starts_with("Meridian") {
            let axis = Vec3::new(62., 0., -53.) * scale;
            piece.append(out, at, scale, turn, |local, _, base, light| {
                let tag = if light.max_element() > 0. { 86_748. } else { 86_747. };
                (base, crate::scenery_finish::rotor(tag, turn * (local - axis)))
            });
            return true;
        }
        if matches!(self, Self::GrainExchange) && matches!(node, "ScaleHand" | "ScalePlate") {
            piece.append(out, at, scale, turn, |local, _, base, _| {
                if node == "ScalePlate" {
                    return (base, [86_746., 0.]);
                }
                let d = local / scale - Vec3::new(137.772, 17.692, 0.);
                (base, crate::scenery_finish::rotor(86_745., Vec3::new(d.x, 0., d.y)))
            });
            return true;
        }
        if matches!(self, Self::Gables | Self::Turret | Self::Quatrefoil)
            && !node.ends_with("Snow")
        {
            piece.append_finished(out, at, scale, turn, |local, _, base, light, finish| {
                if light.max_element() <= 0. {
                    return (base, finish);
                }
                let pigment = base + light * 0.1;
                if light.y > light.x {
                    // Use the same spatial phase for separate wings. Only the
                    // green panes carry the organ's travelling light.
                    (pigment, [86_743., local.x / (8. * scale.x)])
                } else {
                    (pigment, [ATLAS_LIGHT_UV[0], 0.48])
                }
            });
            return true;
        }
        if (matches!(self, Self::Netmender) && node == "Braid")
            || (matches!(self, Self::Quiltworks) && node == "LakeCompass")
        {
            piece.append(out, at, scale, turn, |local, _, base, _| {
                let p = local / scale;
                let uv = if node == "Braid" {
                    [86_753., ((p.x - 5.316) / 47.586).clamp(0., 1.)]
                } else {
                    [86_754., (-p.y / 19.36).clamp(0., 1.)]
                };
                (base, uv)
            });
            return true;
        }
        if matches!(self, Self::Deckhouse) && node == "Pennant" {
            pennant(out, piece, at, scale, turn, 433., 20.811);
            return true;
        }
        if matches!(self, Self::Headland | Self::Pierhead) {
            let start = out.positions.len();
            piece.append_finished(out, at, scale, turn, |_, _, base, light, finish| {
                if light.max_element() <= 0. {
                    return (base, finish);
                }
                if light.z > light.x {
                    // The signal cabinet's cyan indicator follows the same
                    // harbor feed as the lamp and the panel below deck.
                    return (base, [86_734., 0.]);
                }
                (base, [ATLAS_LIGHT_UV[0], 0.76])
            });
            return out.positions.len() > start;
        }
        if matches!(self, Self::Binnacle) {
            piece.append_finished(out, at, scale, turn, |_, _, base, light, finish| {
                (base, if light.max_element() > 0. { [86_734., 0.] } else { finish })
            });
            return true;
        }
        if matches!(self, Self::Fresnel) && !node.ends_with("Pedestal") {
            piece.append(out, at, scale, turn, |local, _, base, light| {
                let tag = match node {
                    "Pinion" => 86_733.,
                    "PierPrisms" | "CliffPrisms" if light.max_element() > 0. => 86_732.,
                    "PierPrisms" | "CliffPrisms" if base.z > base.x => 86_731.,
                    _ => 86_730.,
                };
                (base, crate::scenery_finish::rotor(tag, turn * local))
            });
            return true;
        }
        if matches!(self, Self::Manifest) && node == "PortDial" {
            dial(out, piece, at, scale, turn, 0., 9.769);
            return true;
        }
        if matches!(self, Self::Bluffshop) && node == "MarketDial" {
            dial(out, piece, at, scale, turn, 0., 5.821);
            return true;
        }
        if matches!(self, Self::Study) && node == "clock"
            && let Some(face) = self.collection().and_then(|kit| kit.get("AlarmDial"))
        {
            dial(out, face, at, scale, turn, 4.855, 3.151);
        }
        let scope = match (self, node) {
            (Self::Monitors, "Trace") => Some((-27., 30.6)),
            (Self::Limnology, "Sounding") => Some((-27., 42.)),
            _ => None,
        };
        if let Some((start, width)) = scope {
            piece.append(out, at, scale, turn, |local, _, base, light| {
                // Only the phosphor tube has a moving highlight. Map its
                // authored endpoints to 0..1 in the screen's own frame.
                let u = ((local.x / scale.x - start) / width).clamp(0., 1.);
                (base + light * 0.12, [ATLAS_SCOPE_UV[0], u])
            });
            return true;
        }
        let fire = matches!(self, Self::Kiln)
            || (matches!(self, Self::Hearth) && node == "Coals")
            || (matches!(self, Self::Watchroom) && node == "Range");
        place(out, piece, at, scale, turn, fire);
        true
    }
}

/// A positioned object in a single piece of furniture. Coordinates are
/// source pixels, with +Z toward the aisle.
#[derive(Clone, Copy)]
pub(super) struct Prop {
    suite: Suite,
    name: &'static str,
    origin: Vec3,
    scale: f32,
    angle: f32,
}

impl Prop {
    pub(super) fn new(suite: Suite, name: &'static str, origin: [f32; 3]) -> Self {
        Self { suite, name, origin: Vec3::from_array(origin), scale: 1., angle: 0. }
    }

    pub(super) fn turned(mut self, angle: f32, scale: f32) -> Self {
        self.angle = angle;
        self.scale = scale;
        self
    }

    pub(super) fn ready(&self) -> bool {
        self.suite.has(self.name)
    }

    pub(super) fn install(&self, mesh: &mut SurfaceMeshData, center: Vec3, unit: Vec3) {
        self.suite.attach(
            mesh,
            self.name,
            center + self.origin * unit,
            self.scale * unit,
            Quat::from_rotation_y(self.angle),
        );
    }
}

/// Store each side's local coordinates in a common, 32-unit clock face.
pub(super) fn dial(
    out: &mut SurfaceMeshData,
    face: &pieces::Piece,
    at: Vec3,
    scale: Vec3,
    turn: Quat,
    height: f32,
    radius: f32,
) {
    let front = turn * Vec3::Z;
    face.append(out, at, scale, turn, |p, normal, ink, _| {
        let q = p / scale;
        let factor = 16. / radius;
        let u = q.x * normal.dot(front).signum() * factor;
        let v = (q.y - height) * factor;
        (ink * 0.92, [86_800. + u, 85_600. + v])
    });
}

pub(super) fn place(
    out: &mut SurfaceMeshData,
    piece: &pieces::Piece,
    at: Vec3,
    scale: Vec3,
    turn: Quat,
    fire: bool,
) {
    piece.append_finished(out, at, scale, turn, |local, n, base, light, finish| {
        let lit = light.max_element();
        if lit > 0. {
            // Negative intensity marks the live coals, never lamps or screens.
            let gain = (0.73 * lit).min(1.24);
            return (base + light * 0.12, [ATLAS_LIGHT_UV[0], if fire { -gain } else { gain }]);
        }
        let up = n.y.max(0.);
        let side = n.dot(Vec3::new(-0.44, 0.64, 0.63)).max(0.);
        let shade = 0.70 + 0.12 * up + 0.31 * side;
        let contact = (local.y / (scale.y * 3.2)).clamp(0., 1.);
        let bounce = Vec3::new(0.024, 0.013, 0.007) * (1. - up);
        ((base * shade + bounce) * (0.73 + contact * 0.27), finish)
    });
}

/// An open pot measured from the model's southwest corner in Blender XYZ.
pub(super) fn flue(
    mesh: &mut TerrainMeshData,
    anchor: Vec3,
    unit: Vec3,
    doorway: Vec2,
    [x, y, height]: [f32; 3],
) {
    mesh.flues.push((anchor + Vec3::new(x, height, -y) * unit, doorway));
}

pub(super) fn unit(g: &GridGeometry) -> Vec3 {
    Vec3::new(g.tile_width, g.tile_height, g.tile_height) / 8.
}

/// Resolve every layer before claiming any floor area. A partly loaded
/// drawing can still use its original flat illustration.
#[derive(Clone, Copy)]
pub(super) struct Model {
    main: &'static pieces::Piece,
    cover: Option<&'static pieces::Piece>,
}

impl Model {
    fn single(suite: Suite, name: &str) -> Option<Self> {
        Some(Self { main: suite.collection()?.get(name)?, cover: None })
    }

    pub(super) fn bed(quilt: Quilt) -> Option<Self> {
        let kit = Suite::Heirlooms.collection()?;
        let name = match quilt {
            Quilt::Pine => "Pine",
            Quilt::Rose => "Rose",
            Quilt::Lake => "Lake",
            Quilt::Wheat => "Wheat",
            Quilt::Heather => "Heather",
        };
        Some(Self { main: kit.get("Maple")?, cover: Some(kit.get(name)?) })
    }

    pub(super) fn put(self, mesh: &mut SurfaceMeshData, at: Vec3, scale: Vec3, turn: Quat) {
        let first = mesh.positions.len();
        place(mesh, self.main, at, scale, turn, false);
        if let Some(quilt) = self.cover {
            place(mesh, quilt, at, scale, turn, false);
        }
        mesh.cutaway_ranges.push(first..mesh.positions.len());
    }
}

pub(super) struct Fitting {
    model: Model,
    column: usize,
    row: usize,
    floor: usize,
    width: usize,
    height: usize,
    inset: f32,
    turn: Quat,
    owner: &'static str,
}

impl Fitting {
    fn cells(&self, width: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.height * self.width)
            .map(move |i| (self.row + i / self.width) * width + self.column + i % self.width)
    }
}

pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) -> Vec<Fitting> {
    let mut found = Vec::new();
    if matches!(frame.map_id.as_ref(), "MnR01Farmhouse" | "MnR02Farmhouse") {
        return farm::reserve(frame, cells, g, reserved);
    }
    // Left column, elevation rows and distance of centre behind south edge.
    let (floor_bank, floor_block, floor_col, furniture):
        (&str, u16, i32, &[(i32, usize, f32, Suite, &str)]) = match frame.map_id.as_ref() {
        "MnWinonaHome2F" => (
            "mn_echo_loft", 0x45, 12,
            &[(8, 3, 6.52, Suite::Loft, "Tube"), (10, 4, 5.18, Suite::Loft, "JuniperBooks")],
        ),
        "MnWinonaHome1F" => (
            "mn_echo_kitchen", 0x42, 16,
            &[
                (0, 2, 8., Suite::Kitchen, "Range"),
                (2, 2, 8., Suite::Kitchen, "Washstand"),
                (4, 3, 8., Suite::Kitchen, "Icebox"),
                (8, 3, 6.52, Suite::Loft, "Tube"),
                (10, 3, 7.49, Suite::Kitchen, "Crockery"),
            ],
        ),
        _ => return stations::reserve(frame, cells, g, reserved).into_iter().collect(),
    };
    let (Ok(fc), Ok(fr)) = (
        usize::try_from(floor_col - frame.grid_origin.x),
        usize::try_from(4 - frame.grid_origin.y),
    ) else {
        return found;
    };
    if cells.len() != g.width * g.height || fc + 2 > g.width || fr + 2 > g.height {
        return found;
    }
    let floor = fr * g.width + fc;
    if !(0..4).all(|k| {
        let s = &cells[floor + (k / 2) * g.width + k % 2].source;
        s.tileset_id.as_ref() == floor_bank && s.metatile_id == floor_block
            && usize::from(s.subtile_column) == k % 2 && usize::from(s.subtile_row) == k / 2
    }) {
        return found;
    }
    for &(x, height, inset, suite, name) in furniture {
        let (Ok(column), Ok(row)) = (
            usize::try_from(x - frame.grid_origin.x),
            usize::try_from(4 - height as i32 - frame.grid_origin.y),
        ) else {
            continue;
        };
        if column + 2 > g.width || row + height > g.height {
            continue;
        }
        let Some(model) = Model::single(suite, name) else { continue };
        let item = Fitting {
            model, column, row, floor, width: 2, height, inset,
            turn: Quat::IDENTITY, owner: "northstar/home",
        };
        if !item.cells(g.width).enumerate().all(|(k, index)| {
            let s = &cells[index].source;
            let expected = Some(((k % 2) as u8, (k / 2) as u8, 2, height));
            !reserved[index] && i32::from(s.subtile_column) == (x + (k % 2) as i32) % 4
                && if floor_bank == "mn_echo_loft" {
                    s.metatile_id == 3 && crate::interior::player_room_fixture_group(s) == expected
                } else {
                    let block = match x {
                        0 | 2 => 0x07,
                        4 => 0x0f,
                        _ => 0x11,
                    };
                    s.metatile_id == block && crate::players_house::upright_fixture_local(s) == expected
                }
        }) {
            continue;
        }
        for i in item.cells(g.width) {
            reserved[i] = true;
        }
        found.push(item);
    }
    found
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    fittings: &[Fitting],
    claimed: &mut [bool],
) {
    for item in fittings {
        for i in item.cells(g.width) {
            claimed[i] = true;
            mesh.authored_cells[i] = Some(item.owner);
            let (x, z) = (i % g.width, i / g.width);
            let (w, e, n, s) = g.bounds(x, z);
            let phase = item.floor + (x - item.column) % 2
                + ((item.row + item.height - z) % 2) * g.width;
            append_top(&mut mesh.textured, [w, e, n, s], 0., g.uv(phase % g.width, phase / g.width));
        }
        let (west, _, _, south) = g.bounds(item.column, item.row + item.height - 1);
        let at = Vec3::new(
            west + g.tile_width * item.width as f32 * 0.5,
            0.,
            south - item.inset * g.tile_height / 8.,
        );
        item.model.put(&mut mesh.solid, at, unit(g), item.turn);
    }
}

/// Keep the sewn pattern and both faces together by measuring distance from
/// the hoist in original model pixels, before turning into the prevailing wind.
pub(super) fn pennant(
    out: &mut SurfaceMeshData,
    cloth: &pieces::Piece,
    at: Vec3,
    scale: Vec3,
    turn: Quat,
    hoist: f32,
    length: f32,
) {
    cloth.append(out, at, scale, turn, |local, _, base, _| {
        let fly = ((local.x / scale.x - hoist) / length).clamp(0., 1.);
        (base, [86_742., fly])
    });
}
