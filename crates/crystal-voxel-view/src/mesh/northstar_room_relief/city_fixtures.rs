//! Exact source-authenticated Minnesota clinical/heritage furnishings.
//! Every full object first acquires all of its original blocked quarters;
//! gameplay, named signs, trainers and live warp tiles remain native.
use super::*;
#[path="weather_station.rs"]
mod weather_station;
#[path="warming_house.rs"]
mod warming_house;
#[path="tackle_shop.rs"]
mod tackle_shop;
#[path="river_cabin.rs"]
mod river_cabin;
#[path="mille_observatory.rs"]
mod mille_observatory;
#[path="brainerd_lockworks.rs"]
mod brainerd_lockworks;
#[path="ely_portage.rs"]
mod ely_portage;
#[path="moorhead_grain.rs"]
mod moorhead_grain;
#[path="marais_harbor.rs"]
mod marais_harbor;
#[path = "waterfront.rs"]
mod waterfront;
#[path="millwright_hall.rs"]
mod millwright_hall;
#[path="river_library.rs"]
mod river_library;
#[path="border_cafe.rs"]
mod border_cafe;
#[path="logging_gallery.rs"]
mod logging_gallery;

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    Ecg,
    Cot,
    TestBench,
    Fabrication,
    AuxiliaryMonitor,
    MobilityScan,
    MobilityCalibration,
    Electrodes,
    CutawayCase,
    Consumables,
    PulseProbe,
    LeadKit,
    PartsTrays,
    LotReader,
    Coils,
    TestSpools,
    Samples,
    InstrumentCabinet,
    TraceStation,
    TraceAssembly,
    Logging,
    Mill,
    RiverArchive,
    WeatherGauge,
    WeatherIceChart,
    WeatherRadio,
    WeatherSurveyMap,
    WarmingBench,
    WarmingStove,
    WarmingScarfTable,
    WarmingSupply,
    TackleTank,
    TackleRodRack,
    TackleNets,
    TackleOars,
    TackleLures,
    TackleCounter,
    RiverTank,
    RiverBench,
    RiverChest,
    RiverOars,
    MilleModel,
    MilleSonar,
    MilleCharts,
    MilleConsole,
    BrainerdSignal,
    BrainerdLock,
    BrainerdRelayBench,
    BrainerdRelayCabinet,
    BrainerdParts,
    ElyCharts,
    ElyTools,
    ElyHarness,
    ElyPacks,
    ElyCounter,
    MoorSorter,
    MoorSoil,
    MoorDesk,
    MoorCabinet,
    MoorSacks,
    MoorSamples,
    MaraisCatch,
    MaraisBuoys,
    MaraisCold,
    MaraisCrates,
    MaraisDesk,
    MillwrightModel,
    MillwrightGauge,
    MillwrightBench,
    MillwrightSpares,
    LibraryRearBooks,
    LibrarySideBooks,
    LibraryStools,
    LibraryReadingDesk,
    CafeStove,
    CafeDrinks,
    CafeCheckout,
    CafeBread,
    CafeBooth,
    CafeTea,
    MuseumArchive,
    MuseumMap,
    MuseumCatalogue,
    MuseumSeats,
}

#[derive(Clone, Copy)]
struct Fixture {
    kind: Kind,
    rect: [usize; 4],
    role: u8,
    donor: [usize; 2],
}
const fn f(kind: Kind, rect: [usize; 4], role: u8, donor: [usize; 2]) -> Fixture {
    Fixture {
        kind,
        rect,
        role,
        donor,
    }
}
fn fixtures(map: &str) -> &'static [Fixture] {
    use Kind::*;
    const PULSE: &[Fixture] = &[
        f(Ecg, [2, 2, 4, 2], b'D', [8, 5]),
        f(TestBench, [10, 2, 4, 2], b'D', [8, 5]),
        f(Cot, [2, 6, 6, 2], b'D', [8, 5]),
        f(AuxiliaryMonitor,[6,2,2,2],b'M',[8,5]),
        f(Electrodes,[14,2,2,2],b'D',[8,5]),
        f(CutawayCase,[12,6,2,2],b'D',[8,5]),
        f(Consumables,[14,6,2,2],b'D',[8,5]),
        f(PulseProbe,[12,8,2,2],b'M',[8,5]),
        f(LeadKit,[14,8,2,2],b'D',[8,5]),
        f(InstrumentCabinet,[2,10,4,2],b'D',[8,5]),
    ];
    const DEVICE: &[Fixture] = &[
        f(Fabrication, [2, 2, 8, 2], b'D', [8, 5]),
        f(TraceAssembly,[10,2,8,2],b'D',[8,5]),
        f(PartsTrays,[2,6,4,2],b'D',[8,5]),
        f(LotReader,[8,6,4,2],b'D',[8,5]),
        f(Coils,[12,6,2,2],b'M',[8,5]),
        f(TestSpools,[2,8,2,2],b'M',[8,5]),
        f(Samples,[4,8,2,2],b'D',[8,5]),
        f(TraceStation,[16,8,2,2],b'D',[8,5]),
        f(InstrumentCabinet,[2,10,4,2],b'D',[8,5]),
    ];
    const MOBILITY: &[Fixture] = &[
        f(Cot, [2, 2, 6, 2], b'D', [8, 5]),
        f(Ecg, [10, 2, 4, 2], b'D', [8, 5]),
        f(MobilityScan,[2,6,4,2],b'D',[8,5]),
        f(MobilityCalibration,[12,6,4,2],b'D',[8,5]),
        f(AuxiliaryMonitor,[2,10,2,2],b'M',[8,5]),
        f(InstrumentCabinet,[14,10,2,2],b'D',[8,5]),
    ];
    const LOGGING: &[Fixture] = &[
        f(Logging, [2, 2, 4, 2], b'S', [6, 5]),
        f(Mill, [8, 2, 4, 2], b'S', [6, 5]),
        f(MuseumArchive,[2,6,2,2],b'S',[6,5]),
        f(MuseumMap,[10,6,2,2],b'D',[6,5]),
        f(MuseumCatalogue,[2,8,2,2],b'B',[6,5]),
        f(MuseumSeats,[10,8,2,1],b'D',[6,5]),
    ];
    const LIBRARY: &[Fixture] = &[
        f(RiverArchive,[2,2,2,2],b'D',[4,5]),
        f(LibraryRearBooks,[4,2,4,2],b'S',[4,5]),
        f(LibrarySideBooks,[2,4,2,2],b'S',[4,5]),
        f(LibraryStools,[2,6,2,1],b'D',[4,5]),
        f(LibraryReadingDesk,[6,6,2,2],b'B',[4,5]),
    ];
    const WEATHER:&[Fixture]=&[
        f(WeatherGauge,[2,2,4,2],b'B',[5,5]),
        f(WeatherIceChart,[6,2,4,2],b'B',[5,5]),
        f(WeatherRadio,[2,6,2,2],b'D',[5,5]),
        f(WeatherSurveyMap,[8,6,2,2],b'D',[5,5]),
    ];
    const WARMING:&[Fixture]=&[
        f(WarmingBench,[2,2,2,2],b'B',[4,5]),
        f(WarmingStove,[6,2,2,2],b'D',[4,5]),
        f(WarmingScarfTable,[2,6,2,2],b'D',[4,5]),
        f(WarmingSupply,[6,4,2,2],b'S',[4,5]),
    ];
    const TACKLE:&[Fixture]=&[
        f(TackleTank,[2,2,2,2],b'D',[5,5]),
        f(TackleRodRack,[4,2,2,2],b'D',[5,5]),
        f(TackleNets,[6,2,2,2],b'D',[5,5]),
        f(TackleOars,[8,2,2,2],b'D',[5,5]),
        f(TackleLures,[2,6,2,2],b'D',[5,5]),
        f(TackleCounter,[8,6,2,2],b'B',[5,5]),
    ];
    const RIVER:&[Fixture]=&[
        f(RiverTank,[2,2,2,2],b'D',[4,5]),
        f(RiverBench,[6,2,2,2],b'B',[4,5]),
        f(RiverChest,[6,4,2,2],b'S',[4,5]),
        f(RiverOars,[2,6,2,2],b'D',[4,5]),
    ];
    const MILLE:&[Fixture]=&[
        f(MilleModel,[4,2,6,4],b'D',[8,7]),
        f(MilleSonar,[12,2,2,2],b'D',[8,7]),
        f(MilleCharts,[2,6,2,2],b'D',[8,7]),
        f(MilleConsole,[12,6,2,2],b'M',[8,7]),
    ];
    const LOCKWORKS:&[Fixture]=&[
        f(BrainerdSignal,[2,2,4,2],b'W',[8,5]),
        f(BrainerdLock,[10,2,4,2],b'D',[8,5]),
        f(BrainerdRelayBench,[2,6,4,2],b'B',[8,5]),
        f(BrainerdRelayCabinet,[12,6,2,2],b'D',[8,5]),
        f(BrainerdParts,[12,8,2,2],b'D',[8,5]),
    ];
    const ELY:&[Fixture]=&[
        f(ElyCharts,[2,2,4,2],b'D',[8,5]),
        f(ElyTools,[10,2,4,2],b'D',[8,5]),
        f(ElyHarness,[2,6,4,2],b'D',[8,5]),
        f(ElyPacks,[12,6,2,2],b'D',[8,5]),
        f(ElyCounter,[12,8,2,2],b'D',[8,5]),
    ];
    const MOOR:&[Fixture]=&[
        f(MoorSorter,[2,2,4,2],b'D',[8,6]),
        f(MoorSoil,[10,2,4,2],b'D',[8,6]),
        f(MoorDesk,[2,4,2,2],b'D',[8,6]),
        f(MoorCabinet,[14,4,2,2],b'D',[8,6]),
        f(MoorSacks,[2,8,4,2],b'D',[8,6]),
        f(MoorSamples,[12,8,4,2],b'D',[8,6]),
    ];
    const MARAIS:&[Fixture]=&[
        f(MaraisCatch,[2,2,4,2],b'D',[8,5]),
        f(MaraisBuoys,[10,2,4,2],b'D',[8,5]),
        f(MaraisCold,[2,6,4,2],b'D',[8,5]),
        f(MaraisCrates,[12,6,2,2],b'C',[8,5]),
        f(MaraisDesk,[2,8,2,2],b'D',[8,5]),
    ];
    const MILLWRIGHT:&[Fixture]=&[
        f(MillwrightModel,[2,2,4,2],b'D',[5,5]),
        f(MillwrightGauge,[8,2,2,2],b'D',[5,5]),
        f(MillwrightBench,[2,6,2,2],b'B',[5,5]),
        f(MillwrightSpares,[8,6,2,2],b'D',[5,5]),
    ];
    const CAFE:&[Fixture]=&[
        f(CafeStove,[2,2,2,2],b'D',[5,5]),
        f(CafeDrinks,[4,2,2,2],b'D',[5,5]),
        f(CafeCheckout,[6,2,2,2],b'D',[5,5]),
        f(CafeBread,[8,2,2,2],b'D',[5,5]),
        f(CafeBooth,[2,6,2,2],b'D',[5,5]),
        f(CafeTea,[8,6,2,2],b'B',[5,5]),
    ];
    match map {
        "MnMinneapolisPulseLab" => PULSE,
        "MnMinneapolisDeviceWorks" => DEVICE,
        "MnRochesterMobilityLab" => MOBILITY,
        "MnGrandRapidsLoggingMuseum" => LOGGING,
        "MnGrandRapidsRiverLibrary" => LIBRARY,
        "MnInternationalFallsWeatherStation" => WEATHER,
        "MnInternationalFallsWarmingHouse" => WARMING,
        "MnInternationalFallsTackleShop" => TACKLE,
        "MnGrandRapidsRiverCabin" => RIVER,
        "MnWcnMilleLacsObservatory" => MILLE,
        "MnWcnBrainerdLockworks" => LOCKWORKS,
        "MnWcnElyPortageWorkshop" => ELY,
        "MnWcnMoorheadGrainExchange" => MOOR,
        "MnWcnGrandMaraisHarborCooperative" => MARAIS,
        "MnGrandRapidsMillwrightHall" => MILLWRIGHT,
        "MnInternationalFallsBorderCafe" => CAFE,
        _ => &[],
    }
}
fn owns(f:&Fixture,x:usize,z:usize,role:u8)->bool {
    let [l,t,w,h]=f.rect;
    let expected=match f.kind {
        Kind::WarmingSupply if (x,z)==(7,4)=>b'D',
        Kind::TackleNets if z==3=>b'S',
        Kind::RiverChest if (x,z)==(6,4)=>b'C',
        Kind::RiverChest if (x,z)==(7,4)=>b'P',
        Kind::MillwrightModel if x>=4=>b'B',
        Kind::LibraryRearBooks if (x,z)==(5,2)=>b'D',
        Kind::LibraryReadingDesk if z==7=>b'D',
        Kind::CafeDrinks|Kind::CafeCheckout|Kind::CafeBread if z==3=>b'S',
        Kind::CafeTea if z==7=>b'D',
        Kind::MuseumCatalogue if z==9=>b'D',
        _=>f.role,
    };
    role==expected && (l..l+w).contains(&x) && (t..t+h).contains(&z)
}
pub(super) fn wall(k: &mut Kit<'_>, role: u8) -> bool {
    waterfront::wall(k, role)
        || warming_house::back_wall(k, role)
        || river_cabin::back_wall(k, role)
        || river_library::wall(k, role)
        || border_cafe::back_wall(k, role)
        || logging_gallery::back_wall(k, role)
}
pub(super) fn floor(k: &mut Kit<'_>, role: u8) -> bool {
    if fixtures(&plans()[k.plot.plan].map).iter().any(|f| owns(f,k.plot.x,k.plot.z,role)) {
        // The weather station has a source-local physical flooring base.
        // Never lay the old instrument bitmap on the walk surface.
        if plans()[k.plot.plan].map=="MnInternationalFallsWeatherStation" {
            weather_station::floor(k);
        } else if plans()[k.plot.plan].map=="MnInternationalFallsWarmingHouse" {
            warming_house::floor(k);
        } else if plans()[k.plot.plan].map=="MnInternationalFallsTackleShop" {
            tackle_shop::floor(k);
        } else if plans()[k.plot.plan].map=="MnGrandRapidsRiverCabin" {
            river_cabin::floor(k);
        } else if plans()[k.plot.plan].map=="MnWcnMilleLacsObservatory" {
            mille_observatory::floor(k);
        } else if plans()[k.plot.plan].map=="MnWcnBrainerdLockworks" {
            brainerd_lockworks::floor(k);
        } else if plans()[k.plot.plan].map=="MnWcnElyPortageWorkshop" {
            ely_portage::floor(k);
        } else if plans()[k.plot.plan].map=="MnWcnMoorheadGrainExchange" {
            moorhead_grain::floor(k);
        } else if plans()[k.plot.plan].map=="MnWcnGrandMaraisHarborCooperative" {
            marais_harbor::floor(k);
        } else if plans()[k.plot.plan].map=="MnGrandRapidsMillwrightHall" {
            millwright_hall::floor(k);
        } else if plans()[k.plot.plan].map=="MnGrandRapidsRiverLibrary" && (k.plot.x>=4||k.plot.z>=4) {
            river_library::floor(k);
        } else if plans()[k.plot.plan].map=="MnInternationalFallsBorderCafe" {
            border_cafe::floor(k);
        } else if plans()[k.plot.plan].map=="MnGrandRapidsLoggingMuseum" && k.plot.z>=6 {
            logging_gallery::floor(k);
        } else if !floor_material::furnishing_base(k,1,1) { k.top(0.02); }
        true
    } else {
        false
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    waterfront::equipment(mesh, g, plots, &p.map);
    for f in fixtures(&p.map) {
        let members=if matches!(f.kind,Kind::WarmingSupply|Kind::TackleNets|Kind::RiverChest|Kind::MillwrightModel|Kind::LibraryRearBooks|Kind::LibraryReadingDesk|Kind::CafeDrinks|Kind::CafeCheckout|Kind::CafeBread|Kind::CafeTea|Kind::MuseumCatalogue) {
            // Supply cupboard and net shelf use mixed display/bookshelf
            // quarters; require their entire authentic native lot.
            let pp:Vec<_>=plots.iter().filter(|p|owns(f,p.x,p.z,p.role)
                && p.indices(g.width).iter().all(|&i|mesh.authored_cells[i]==Some("northstar/room-relief"))).collect();
            (pp.len()==f.rect[2]*f.rect[3]).then_some(pp)
        } else {link::group(mesh,g,plots,f.role,f.rect)};
        let Some(pp)=members else {continue;};
        let first_s = mesh.solid.positions.len();
        let first_t = mesh.textured.positions.len();
        let mut k = link::model(mesh, g, &pp, finish(&p.style));
        if weather_station::fixture(&mut k,f.kind) || warming_house::fixture(&mut k,f.kind) || tackle_shop::fixture(&mut k,f.kind) || river_cabin::fixture(&mut k,f.kind) || mille_observatory::fixture(&mut k,f.kind) || brainerd_lockworks::fixture(&mut k,f.kind) || ely_portage::fixture(&mut k,f.kind) || moorhead_grain::fixture(&mut k,f.kind) || marais_harbor::fixture(&mut k,f.kind) || millwright_hall::fixture(&mut k,f.kind) || river_library::fixture(&mut k,f.kind) || border_cafe::fixture(&mut k,f.kind) || logging_gallery::fixture(&mut k,f.kind) {
            // Physical floor is already generated once per exact source cell.
        } else if medical_rooms::fixture(&mut k,f.kind) {
            floor_material::furnishing_base(&mut k,f.rect[2],f.rect[3]);
        } else {
            signature::field_fixture(&mut k, f.kind, f.rect[2], f.rect[3], f.donor);
        }
        waterfront::face_aisle(&mut k, f.kind, first_s);
        k.mesh
            .solid
            .cutaway_ranges
            .push(first_s..k.mesh.solid.positions.len());
        if first_t != k.mesh.textured.positions.len() {
            k.mesh
                .textured
                .cutaway_ranges
                .push(first_t..k.mesh.textured.positions.len());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn medical_and_museum_fixtures_match_exact_native_room_plans() {
        let mut count = 0;
        for p in plans() {
            for f in fixtures(&p.map) {
                let [x, z, w, h] = f.rect;
                assert!((z..z + h).all(|z| (x..x + w).all(|x| owns(f,x,z,p.role(x,z)))));
                assert_eq!(p.role(f.donor[0], f.donor[1]), b'.');
                count += w * h;
            }
        }
        assert_eq!(count, 524);
        let museum=plans().iter().find(|p|p.map=="MnGrandRapidsLoggingMuseum").unwrap();
        assert_eq!((museum.width,museum.height),(14,12));
        let museum_groups=fixtures(&museum.map);
        assert_eq!(museum_groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),30);
        for z in 0..12 {for x in 0..14 {
            let role=logging_gallery::rear_role(x,z);
            if z<2 {assert_eq!(museum.cell(x,z),role.map(|r|(0x0a,r)));}
            else {assert_eq!(role,None);}
        }}
        for z in 2..10 {for x in 2..12 {
            let intended=(((2..=5).contains(&x)||(8..=11).contains(&x))&&(2..=3).contains(&z)) ||
                (((2..=3).contains(&x)||(10..=11).contains(&x))&&(6..=7).contains(&z)) ||
                ((2..=3).contains(&x)&&(8..=9).contains(&z)) ||
                ((10..=11).contains(&x)&&z==8);
            assert_eq!(museum_groups.iter().filter(|f|owns(f,x,z,museum.role(x,z))).count(),usize::from(intended));
            if intended {assert_eq!(museum.cell(x,z).unwrap().0,if z==8&&x>=10{0x03}else{0x0a});}
        }}
        assert_eq!(museum.role(6,4),b'.');
        assert_eq!(museum.role(2,3),b'S');
        let cafe=plans().iter().find(|p|p.map=="MnInternationalFallsBorderCafe").unwrap();
        assert_eq!((cafe.width,cafe.height),(12,10));
        let cafe_groups=fixtures(&cafe.map);
        assert_eq!(cafe_groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),24);
        for z in 0..10 {for x in 0..12 {
            let role=border_cafe::rear_role(x,z);
            if z<2 {assert_eq!(cafe.cell(x,z),role.map(|r|(0x0a,r)));}
            else {assert_eq!(role,None);}
        }}
        for z in 2..8 {for x in 2..10 {
            let intended=((2..=9).contains(&x)&&(2..=3).contains(&z)) ||
                (((2..=3).contains(&x)||(8..=9).contains(&x))&&(6..=7).contains(&z));
            assert_eq!(cafe_groups.iter().filter(|f|owns(f,x,z,cafe.role(x,z))).count(),usize::from(intended));
            if intended {assert_eq!(cafe.cell(x,z).unwrap().0,0x0a);}
        }}
        assert_eq!(cafe.role(6,4),b'.');
        assert_eq!(cafe.role(8,3),b'S');
        let lib=plans().iter().find(|p|p.map=="MnGrandRapidsRiverLibrary").unwrap();
        assert_eq!((lib.width,lib.height),(10,10));
        let mut walls=0;
        for z in 0..10 {for x in 0..10 {
            if let Some(cell)=river_library::shell_role(x,z) {
                assert_eq!(lib.cell(x,z),Some(cell));
                walls+=1;
            }
        }}
        assert_eq!(walls,48);
        let lib_groups=fixtures(&lib.map);
        assert_eq!(lib_groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),22);
        for z in 2..8 {for x in 2..8 {
            let intended=((2..=7).contains(&x)&&(2..=3).contains(&z)) ||
                ((2..=3).contains(&x)&&(4..=6).contains(&z)) ||
                ((6..=7).contains(&x)&&(6..=7).contains(&z));
            assert_eq!(lib_groups.iter().filter(|f|owns(f,x,z,lib.role(x,z))).count(),usize::from(intended));
            if intended {assert_eq!(lib.cell(x,z).unwrap().0,if z==6&&x<4{0x03}else{0x0a});}
        }}
        assert_eq!(lib.role(5,4),b'.');
        assert_eq!(lib.role(6,3),b'S');
        let mill=plans().iter().find(|p|p.map=="MnGrandRapidsMillwrightHall").unwrap();
        assert_eq!((mill.width,mill.height),(12,10));
        let mill_groups=fixtures(&mill.map);
        assert_eq!(mill_groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),20);
        for z in 2..8 {for x in 2..10 {
            let intended=(((2..=5).contains(&x)||(8..=9).contains(&x))&&(2..=3).contains(&z)) ||
                (((2..=3).contains(&x)||(8..=9).contains(&x))&&(6..=7).contains(&z));
            assert_eq!(mill_groups.iter().filter(|f|owns(f,x,z,mill.role(x,z))).count(),usize::from(intended));
            if intended {assert_eq!(mill.cell(x,z).unwrap().0,0x0a);}
        }}
        assert_eq!(mill.role(2,3),b'D');
        assert_eq!(mill.role(4,3),b'B');
        assert_eq!(mill.role(5,4),b'.');
        let marais=plans().iter().find(|p|p.map=="MnWcnGrandMaraisHarborCooperative").unwrap();
        assert_eq!((marais.width,marais.height),(16,12));
        let marais_groups=fixtures(&marais.map);
        assert_eq!(marais_groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),32);
        for z in 2..10 {for x in 2..14 {
            let intended=(((2..=5).contains(&x)||(10..=13).contains(&x))&&(2..=3).contains(&z)) ||
                (((2..=5).contains(&x)||(12..=13).contains(&x))&&(6..=7).contains(&z)) ||
                ((2..=3).contains(&x)&&(8..=9).contains(&z));
            assert_eq!(marais_groups.iter().filter(|f|owns(f,x,z,marais.role(x,z))).count(),usize::from(intended));
            if intended {assert_eq!(marais.cell(x,z).unwrap().0,0x0a);}
        }}
        assert_eq!(marais.role(8,5),b'.');
        assert_eq!(marais.role(12,6),b'C');
        let moor=plans().iter().find(|p|p.map=="MnWcnMoorheadGrainExchange").unwrap();
        assert_eq!((moor.width,moor.height),(18,14));
        let moor_groups=fixtures(&moor.map);
        assert_eq!(moor_groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),40);
        for z in 2..10 {for x in 2..16 {
            let intended=(((2..=5).contains(&x)||(10..=13).contains(&x))&&(2..=3).contains(&z)) ||
                (((2..=3).contains(&x)||(14..=15).contains(&x))&&(4..=5).contains(&z)) ||
                (((2..=5).contains(&x)||(12..=15).contains(&x))&&(8..=9).contains(&z));
            assert_eq!(moor_groups.iter().filter(|f|owns(f,x,z,moor.role(x,z))).count(),usize::from(intended));
            if intended {assert_eq!(moor.cell(x,z).unwrap().0,0x0a);}
        }}
        assert_eq!(moor.role(8,6),b'.');
        assert_eq!(moor.role(5,3),b'D');
        let ely=plans().iter().find(|p|p.map=="MnWcnElyPortageWorkshop").unwrap();
        assert_eq!((ely.width,ely.height),(16,12));
        let ely_groups=fixtures(&ely.map);
        assert_eq!(ely_groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),32);
        for z in 2..10 {for x in 2..14 {
            let intended=(((2..=5).contains(&x)||(10..=13).contains(&x))&&(2..=3).contains(&z)) ||
                ((2..=5).contains(&x)&&(6..=7).contains(&z)) ||
                ((12..=13).contains(&x)&&(6..=9).contains(&z));
            assert_eq!(ely_groups.iter().filter(|f|owns(f,x,z,ely.role(x,z))).count(),usize::from(intended));
            if intended {assert_eq!(ely.cell(x,z).unwrap().0,0x0a);}
        }}
        assert_eq!(ely.role(8,5),b'.');
        let lockworks=plans().iter().find(|p|p.map=="MnWcnBrainerdLockworks").unwrap();
        assert_eq!((lockworks.width,lockworks.height),(16,12));
        let lockworks_groups=fixtures(&lockworks.map);
        assert_eq!(lockworks_groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),32);
        for z in 2..10 {for x in 2..14 {
            let intended=(((2..=5).contains(&x)||(10..=13).contains(&x))&&(2..=3).contains(&z)) ||
                ((2..=5).contains(&x)&&(6..=7).contains(&z)) ||
                ((12..=13).contains(&x)&&(6..=9).contains(&z));
            assert_eq!(lockworks_groups.iter().filter(|f|owns(f,x,z,lockworks.role(x,z))).count(),usize::from(intended));
            if intended {assert_eq!(lockworks.cell(x,z).unwrap().0,0x0a);}
        }}
        assert_eq!(lockworks.role(8,5),b'.');
        assert_eq!(lockworks.role(3,3),b'W');
        let mille=plans().iter().find(|p|p.map=="MnWcnMilleLacsObservatory").unwrap();
        assert_eq!((mille.width,mille.height),(16,12));
        let mille_groups=fixtures(&mille.map);
        assert_eq!(mille_groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),36);
        for z in 2..8 {for x in 2..14 {
            let intended=((4..=9).contains(&x)&&(2..=5).contains(&z)) ||
                ((12..=13).contains(&x)&&((2..=3).contains(&z)||(6..=7).contains(&z))) ||
                ((2..=3).contains(&x)&&(6..=7).contains(&z));
            assert_eq!(mille_groups.iter().filter(|f|owns(f,x,z,mille.role(x,z))).count(),usize::from(intended));
            if intended {assert_eq!(mille.cell(x,z).unwrap().0,0x0a);}
        }}
        assert_eq!(mille.role(8,7),b'.');
        let cabin=plans().iter().find(|p|p.map=="MnGrandRapidsRiverCabin").unwrap();
        for z in 0..10 {for x in 0..10 {
            let role=river_cabin::rear_role(x,z);
            if z<2 {assert_eq!(cabin.cell(x,z),role.map(|r|(0x0a,r)));}
            else {assert_eq!(role,None);}
        }}
        assert_eq!((cabin.width,cabin.height),(10,10));
        let cabin_groups=fixtures(&cabin.map);
        assert_eq!(cabin_groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),16);
        for z in 2..8 {for x in 2..8 {
            let intended=((2..=3).contains(&x)&&((2..=3).contains(&z)||(6..=7).contains(&z))) ||
                ((6..=7).contains(&x)&&(2..=5).contains(&z));
            assert_eq!(cabin_groups.iter().filter(|f|owns(f,x,z,cabin.role(x,z))).count(),usize::from(intended));
            if intended {assert_eq!(cabin.cell(x,z).unwrap().0,0x0a);}
        }}
        assert_eq!(cabin.role(6,4),b'C');
        assert_eq!(cabin.role(7,4),b'P');
        let weather=plans().iter().find(|p|p.map=="MnInternationalFallsWeatherStation").unwrap();
        assert_eq!((weather.width,weather.height),(12,10));
        let own=fixtures(&weather.map);
        assert_eq!(own.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),24);
        for z in 2..8 {for x in 2..10 {
            let count=own.iter().filter(|f| {
                let [l,t,w,h]=f.rect;
                (l..l+w).contains(&x)&&(t..t+h).contains(&z)
            }).count();
            if count!=0 { assert_eq!(weather.cell(x,z).unwrap().0,0x0a); }
            assert_eq!(count,usize::from(((2..=3).contains(&z)&&(2..=9).contains(&x))||
                ((6..=7).contains(&z)&&((2..=3).contains(&x)||(8..=9).contains(&x)))));
        }}
        let warm=plans().iter().find(|p|p.map=="MnInternationalFallsWarmingHouse").unwrap();
        for z in 0..10 {for x in 0..10 {
            let role=warming_house::rear_role(x,z);
            if z<2 {assert_eq!(warm.cell(x,z),role.map(|r|(0x0a,r)));}
            else {assert_eq!(role,None);}
        }}
        assert_eq!((warm.width,warm.height),(10,10));
        let groups=fixtures(&warm.map);
        assert_eq!(groups.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),16);
        for z in 2..8 {for x in 2..8 {
            let own=groups.iter().filter(|f|owns(f,x,z,warm.role(x,z))).count();
            let intended=((2..=3).contains(&x)&&((2..=3).contains(&z)||(6..=7).contains(&z)))
                || ((6..=7).contains(&x)&&(2..=5).contains(&z));
            assert_eq!(own,usize::from(intended));
            if intended {assert_eq!(warm.cell(x,z).unwrap().0,0x0a);}
        }}
        assert_eq!(warm.role(7,4),b'D');
        assert_eq!(warm.role(6,4),b'S');
        assert_eq!(warm.role(4,4),b'.');
        let tackle=plans().iter().find(|p|p.map=="MnInternationalFallsTackleShop").unwrap();
        assert_eq!((tackle.width,tackle.height),(12,10));
        let group=fixtures(&tackle.map);
        assert_eq!(group.iter().map(|f|f.rect[2]*f.rect[3]).sum::<usize>(),24);
        for z in 2..8 {for x in 2..10 {
            let own=group.iter().filter(|f|owns(f,x,z,tackle.role(x,z))).count();
            let intended=((2..=3).contains(&z)&&(2..=9).contains(&x)) ||
                ((6..=7).contains(&z)&&((2..=3).contains(&x)||(8..=9).contains(&x)));
            assert_eq!(own,usize::from(intended));
            if intended {assert_eq!(tackle.cell(x,z).unwrap().0,0x0a);}
        }}
        assert_eq!(tackle.role(6,2),b'D');
        assert_eq!(tackle.role(6,3),b'S');
        assert_eq!(tackle.role(6,4),b'.');
        for name in ["MnMinneapolisPulseLab","MnMinneapolisDeviceWorks","MnRochesterMobilityLab"] {
            let p=plans().iter().find(|p|p.map==name).unwrap();
            for z in 2..p.height-2 {for x in 2..p.width-2 {
                let role=p.role(x,z);
                if matches!(role,b'M'|b'D') {
                    assert_eq!(fixtures(name).iter().filter(|f| {
                        let [l,t,w,h]=f.rect;
                        (l..l+w).contains(&x)&&(t..t+h).contains(&z)&&f.role==role
                    }).count(),1,"{name} {x},{z} entire device footprint");
                }
            }}
        }
    }
}
