//! Purpose-built public and domestic rooms in the northern towns.
//! One drawing is authoritative for the movement mask and 16px illustration.
use std::sync::LazyLock;

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use super::{Collection, Interior};

#[derive(Deserialize)]
pub(crate) struct DistrictRoom {
    pub name: String,
    pub constant: String,
    pub town: String,
    pub door: [u16; 2],
    pub frontage: u16,
    pub depth: u16,
    pub offset: u16,
    palette: String,
    floor: [String; 2],
    rows: Vec<String>,
    pub residents: Vec<Resident>,
    pub signs: Vec<Sign>,
    pub quest: Option<Quest>,
    pub shop: Option<Shop>,
}

#[derive(Deserialize)]
pub(crate) struct Resident {
    pub sprite: String,
    pub at: [u16; 2],
    pub facing: String,
}

#[derive(Deserialize)]
pub(crate) struct Sign {
    pub at: [u16; 2],
}

#[derive(Deserialize)]
pub(crate) struct Quest {
    pub flags: Vec<String>,
    pub claimed: String,
    pub item: String,
    pub count: u16,
}

#[derive(Deserialize)]
pub(crate) struct Shop {
    pub id: String,
    pub stock: Vec<String>,
}

pub(crate) static ROOMS: LazyLock<Vec<DistrictRoom>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/towns/northern-districts.json"
    ))
    .expect("northern district room plans")
});

pub(crate) static MED_ROOMS: LazyLock<Vec<DistrictRoom>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/towns/medical-device-district.json"
    ))
    .expect("medical device district rooms")
});

pub(crate) static CITY_NORTH_ROOMS: LazyLock<Vec<DistrictRoom>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/towns/world-city-north/room-plans.json"
    ))
    .expect("native northern public room plans")
});

pub(crate) static SOUTH_ROOMS: LazyLock<Vec<DistrictRoom>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/world-city-south/rooms.json"
    ))
    .expect("southern district rooms")
});
pub(crate) static SOUDAN: LazyLock<DistrictRoom> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/towns/soudan-dry-house.json"
    ))
    .expect("Soudan Dry House floor plan")
});

pub(super) fn plan(name: &str) -> Option<&'static DistrictRoom> {
    ROOMS
        .iter()
        .chain(MED_ROOMS.iter())
        .chain(CITY_NORTH_ROOMS.iter())
        .chain(SOUTH_ROOMS.iter())
        .chain(std::iter::once(&*SOUDAN))
        .find(|room| room.name == name)
}

impl DistrictRoom {
    pub fn width(&self) -> u16 {
        self.rows[0].split_ascii_whitespace().count() as u16 / 2
    }

    pub fn height(&self) -> u16 {
        self.rows.len() as u16 / 2
    }

    pub fn entry(&self) -> u16 {
        self.width() & !1
    }

    // Floors use a leading dot. The outer side walls and front wall are
    // therefore visibly and mechanically solid; only the two exit pads open.
    pub fn blocks(&self) -> Result<Vec<u16>> {
        let stride = usize::from(self.width()) * 2;
        let height = usize::from(self.height()) * 2;
        ensure!(
            stride >= 8 && height >= 8 && self.rows.len() == height,
            "invalid room size in {}",
            self.name
        );
        let rows: Vec<Vec<&str>> = self
            .rows
            .iter()
            .map(|r| r.split_ascii_whitespace().collect())
            .collect();
        ensure!(
            rows.iter().all(|r| r.len() == stride),
            "room width in {}",
            self.name
        );
        let mut blocks = Vec::new();
        for y in (0..height).step_by(2) {
            for x in (0..stride).step_by(2) {
                let solid = |x: usize, y: usize| u8::from(!rows[y][x].starts_with('.'));
                let mask = solid(x, y)
                    | solid(x + 1, y) << 1
                    | solid(x, y + 1) << 2
                    | solid(x + 1, y + 1) << 3;
                let block = if self.name == "MnMinneapolisPulseLab"
                    && (x, y) == (0, 4)
                    && rows[y][x] == ".SouthPulseAnnexUpper"
                {
                    ensure!(mask == 0, "blocked Pulse Lab annex threshold");
                    0x17
                } else if x == usize::from(self.entry()) && y == height - 2 {
                    ensure!(mask == 0, "blocked exit in {}", self.name);
                    0x0b
                } else {
                    match mask {
                        0 => 0x00,
                        1 => 0x0d,
                        2 => 0x0c,
                        3 => 0x03,
                        4 => 0x02,
                        5 => 0x06,
                        8 => 0x01,
                        10 => 0x07,
                        11 => 0x2f,
                        15 => 0x0a,
                        _ => bail!(
                            "unsupported furniture mask {mask} in {} at {x},{y}",
                            self.name
                        ),
                    }
                };
                blocks.push(block);
            }
        }
        Ok(blocks)
    }

    pub(super) fn project(
        &self,
        art: &'static Collection,
        tileset: &str,
        width: usize,
        blocks: &[u16],
    ) -> Result<Option<Interior>> {
        if tileset != "house" || width != usize::from(self.width()) || blocks != self.blocks()? {
            return Ok(None);
        }
        let mut cells = Vec::with_capacity(blocks.len() * 4);
        for (y, row) in self.rows.iter().enumerate() {
            for (x, raw) in row.split_ascii_whitespace().enumerate() {
                let name = match raw {
                    "." => self.floor[(x + y) % 2].as_str(),
                    _ => raw.strip_prefix('.').unwrap_or(raw),
                };
                let block = blocks[y / 2 * width + x / 2];
                let mut cell = art.cell(name, block, &self.palette).with_context(
                    || format!("missing {name} in {}", self.name),
                )?;
                // Exact authored exhibit ownership: the labels remain on the
                // original fully solid museum cases. The 3D model identity is
                // deliberately unchanged by this classic art finish.
                if self.name == "MnGrandRapidsLoggingMuseum"
                    && self.palette == "northGallery"
                    && (2..4).contains(&y)
                {
                    let case = match x {
                        2..=5 => Some(("districtLoggingCase", x - 2)),
                        8..=11 => Some(("districtMillCase", x - 8)),
                        _ => None,
                    };
                    if let Some((prefix, dx)) = case {
                        let suffix = char::from(b'A' + ((y - 2) * 4 + dx) as u8);
                        if name == format!("{prefix}{suffix}") && block == 0x0a {
                            cell.set_classic(art, &format!("craft_{name}"), &self.palette)
                                .context("museum exhibit finish")?;
                        }
                    }
                }
                // Weather-safety quest furniture keeps its original exact
                // source identity and collision. Only the classic 2D
                // instrument appearance is replaced on the verified cells.
                if self.name == "MnInternationalFallsWeatherStation"
                    && self.palette == "northStation" && block == 0x0a
                {
                    let station = match (x,y) {
                        (2..=5,2..=3) => Some(("districtGaugeBench",2,2,4)),
                        (6..=9,2..=3) => Some(("districtChartBench",6,2,4)),
                        (2..=3,6..=7) => Some(("lakeRadio",2,6,2)),
                        (8..=9,6..=7) => Some(("lakeMap",8,6,2)),
                        _ => None,
                    };
                    if let Some((prefix,ox,oy,stride))=station {
                        let suffix=char::from(b'A'+((y-oy)*stride+x-ox) as u8);
                        if name==format!("{prefix}{suffix}") {
                            cell.set_classic(art,&format!("craft_{name}"),&self.palette)
                                .context("weather station instrument finish")?;
                        }
                    }
                }
                // All four northern warming-house pieces retain exact source
                // roles. Only these sixteen existing blocked cells receive
                // their new cozy, three-quarter classic art.
                if self.name=="MnInternationalFallsWarmingHouse"
                    && self.palette=="northWarming" && block==0x0a
                {
                    let furniture=match (x,y) {
                        (2..=3,2..=3)=>Some(("WarmBench",2,2,["lakeCoverA","lakeCoverB","lakeCoverC","lakeCoverD"])),
                        (6..=7,2..=3)=>Some(("WarmStove",6,2,["districtHearthA","districtHearthB","districtHearthC","districtHearthD"])),
                        (2..=3,6..=7)=>Some(("WarmScarfTable",2,6,["lakeSewA","lakeSewB","lakeSewC","lakeSewD"])),
                        (6..=7,4..=5)=>Some(("WarmSupply",6,4,["lakeShelfA","displayjar","lakeShelfB","lakeShelfB"])),
                        _=>None,
                    };
                    if let Some((prefix,ox,oy,expected))=furniture {
                        let i=(y-oy)*2+x-ox;
                        if name==expected[i] {
                            let suffix=char::from(b'A'+i as u8);
                            cell.set_classic(art,&format!("craft_{prefix}{suffix}"),&self.palette)
                                .context("warming house original furniture finish")?;
                        }
                    }
                }
                // Six local tackle displays occupy their exact original
                // solid source cells. The two old identical racks become
                // distinct rod and lure displays, never global tile swaps.
                if self.name=="MnInternationalFallsTackleShop"
                    && self.palette=="northTackle" && block==0x0a
                {
                    let fixture=match (x,y) {
                        (2..=3,2..=3)=>Some(("TackleTank",2,2,["lakeTankA","lakeTankB","lakeTankC","lakeTankD"])),
                        (4..=5,2..=3)=>Some(("TackleRodRack",4,2,["districtTackleRackA","districtTackleRackB","districtTackleRackC","districtTackleRackD"])),
                        (6..=7,2..=3)=>Some(("TackleNets",6,2,["nets","displaybait","lakeShelfB","lakeShelfB"])),
                        (8..=9,2..=3)=>Some(("TackleOars",8,2,["lakeOarsA","lakeOarsB","lakeOarsC","lakeOarsD"])),
                        (2..=3,6..=7)=>Some(("TackleLures",2,6,["districtTackleRackA","districtTackleRackB","districtTackleRackC","districtTackleRackD"])),
                        (8..=9,6..=7)=>Some(("TackleCounter",8,6,["leftBenchrillbow","rightBenchreel","leftApronjar","rightApronbait"])),
                        _=>None,
                    };
                    if let Some((prefix,ox,oy,expected))=fixture {
                        let i=(y-oy)*2+x-ox;
                        if name==expected[i] {
                            let suffix=char::from(b'A'+i as u8);
                            cell.set_classic(art,&format!("craft_{prefix}{suffix}"),&self.palette)
                                .context("Falls tackle source-specific fixture finish")?;
                        }
                    }
                }
                // Keep this cabin's display empty after the recorded release.
                if self.name=="MnGrandRapidsRiverCabin"
                    && self.palette=="northCabin" && block==0x0a
                {
                    let fixture=match (x,y) {
                        (2..=3,2..=3)=>Some(("RiverTank",2,2,["lakeTankA","lakeTankB","lakeTankC","lakeTankD"])),
                        (6..=7,2..=3)=>Some(("RiverBench",6,2,["lakeCoverA","lakeCoverB","lakeCoverC","lakeCoverD"])),
                        (6..=7,4..=5)=>Some(("RiverChest",6,4,["walnutDrawers","displaylamp","lakeShelfB","lakeShelfB"])),
                        (2..=3,6..=7)=>Some(("RiverOars",2,6,["lakeOarsA","lakeOarsB","lakeOarsC","lakeOarsD"])),
                        _=>None,
                    };
                    if let Some((prefix,ox,oy,expected))=fixture {
                        let i=(y-oy)*2+x-ox;
                        if name==expected[i] {
                            let suffix=char::from(b'A'+i as u8);
                            cell.set_classic(art,&format!("craft_{prefix}{suffix}"),&self.palette)
                                .context("river cabin actual fixture finish")?;
                        }
                    }
                }
                // The large bathymetry display has a raised cutaway and
                // depth legend; all original native display cells stay solid.
                if self.name=="MnWcnMilleLacsObservatory"
                    && self.palette=="WcnMillePalette" && block==0x0a
                    && (4..=9).contains(&x) && (2..=5).contains(&y)
                {
                    let (ix,iy)=(x-4,y-2);
                    if name==format!("WcnMillelakeRelief{ix}_{iy}") {
                        cell.set_classic(art,&format!("craft_MilleRelief{ix}_{iy}"),&self.palette)
                            .context("Mille Lacs bathymetric exhibit finish")?;
                    }
                }
                // The actual Brainerd rail signal and lock demonstrations
                // keep their original solid source lot and event coordinates.
                if self.name=="MnWcnBrainerdLockworks"
                    && self.palette=="WcnBrainerdPalette" && block==0x0a
                    && (2..=3).contains(&y)
                {
                    let display=match x {
                        2..=5=>Some(("signalPanel",2)),
                        10..=13=>Some(("lockModel",10)),
                        _=>None,
                    };
                    if let Some((prefix,ox))=display {
                        let (ix,iy)=(x-ox,y-2);
                        if name==format!("WcnBrainerd{prefix}{ix}_{iy}") {
                            cell.set_classic(art,&format!("craft_Brainerd_{prefix}{ix}_{iy}"),&self.palette)
                                .context("Brainerd actual signal and lock displays")?;
                        }
                    }
                }
                // Original Ely outfitter cells now show genuine lake charts,
                // repaired paddles and canvas harnesses, not flat shop icons.
                if self.name=="MnWcnElyPortageWorkshop"
                    && self.palette=="WcnElyPalette" && block==0x0a
                {
                    let gear=match (x,y) {
                        (2..=5,2..=3)=>Some(("portageCharts",2,2)),
                        (10..=13,2..=3)=>Some(("outfitterTools",10,2)),
                        (2..=5,6..=7)=>Some(("packHarness",2,6)),
                        (12..=13,6..=7)=>Some(("expeditionPacks",12,6)),
                        (12..=13,8..=9)=>Some(("equipmentCounter",12,8)),
                        _=>None,
                    };
                    if let Some((prefix,ox,oy))=gear {
                        let (ix,iy)=(x-ox,y-oy);
                        if name==format!("WcnEly{prefix}{ix}_{iy}") {
                            cell.set_classic(art,&format!("craft_Ely_{prefix}{ix}_{iy}"),&self.palette)
                                .context("Ely actual outfitter equipment")?;
                        }
                    }
                }
                // The actual Wet Seed Lot investigation uses the original
                // sorter at (5,3). Preserve that source and its blocked cells,
                // simply depict dry/wet trays and the neighboring soil layers.
                if self.name=="MnWcnMoorheadGrainExchange"
                    && self.palette=="WcnMoorPalette" && block==0x0a
                {
                    let fixture=match (x,y) {
                        (2..=5,2..=3)=>Some(("grainHoppers",2,2)),
                        (10..=13,2..=3)=>Some(("grainSacks",10,2)),
                        (2..=3,4..=5)=>Some(("orderDesk",2,4)),
                        (14..=15,4..=5)=>Some(("grainCabinet",14,4)),
                        (2..=5,8..=9)=>Some(("sampleSacks",2,8)),
                        (12..=15,8..=9)=>Some(("prairieSamples",12,8)),
                        _=>None,
                    };
                    if let Some((prefix,ox,oy))=fixture {
                        let (ix,iy)=(x-ox,y-oy);
                        if name==format!("WcnMoor{prefix}{ix}_{iy}") {
                            cell.set_classic(art,&format!("craft_Moor_{prefix}{ix}_{iy}"),&self.palette)
                                .context("Moorhead actual grain equipment")?;
                        }
                    }
                }
                // Harbor sign lots display their actual named catch table
                // and marker buoys; the existing blocked workstations stay.
                if self.name=="MnWcnGrandMaraisHarborCooperative"
                    && self.palette=="WcnMaraisPalette" && block==0x0a
                {
                    let fixture=match (x,y) {
                        (2..=5,2..=3)=>Some(("packingRail",2,2)),
                        (10..=13,2..=3)=>Some(("netRack",10,2)),
                        (2..=5,6..=7)=>Some(("coldBins",2,6)),
                        (12..=13,6..=7)=>Some(("shippingCrates",12,6)),
                        (2..=3,8..=9)=>Some(("buyingDesk",2,8)),
                        _=>None,
                    };
                    if let Some((prefix,ox,oy))=fixture {
                        let (ix,iy)=(x-ox,y-oy);
                        if name==format!("WcnMarais{prefix}{ix}_{iy}") {
                            cell.set_classic(art,&format!("craft_Marais_{prefix}{ix}_{iy}"),&self.palette)
                                .context("Grand Marais harbor co-op equipment")?;
                        }
                    }
                }
                // Millwright trial uses exact wheel/sluice plates. The art
                // shows their connected trough and service tools, leaving all
                // native interaction and progression untouched.
                if self.name=="MnGrandRapidsMillwrightHall"
                    && self.palette=="northWorkshop" && block==0x0a
                {
                    let fixture=match (x,y) {
                        (2..=5,2..=3)=>Some(("MillModel",2,2,4,["northMillA","northMillB","districtMillSluiceA","districtMillSluiceB","northMillC","northMillD","districtMillSluiceC","districtMillSluiceD"])),
                        (8..=9,2..=3)=>Some(("MillGauge",8,2,2,["districtMillPressure0_0","districtMillPressure0_1","districtMillPressure1_0","districtMillPressure1_1","","","",""])),
                        (2..=3,6..=7)=>Some(("MillBench",2,6,2,["districtBenchA","districtBenchB","districtBenchC","districtBenchD","","","",""])),
                        (8..=9,6..=7)=>Some(("MillSpares",8,6,2,["districtMillSpare0_0","districtMillSpare0_1","districtMillSpare1_0","districtMillSpare1_1","","","",""])),
                        _=>None,
                    };
                    if let Some((prefix,ox,oy,stride,expected))=fixture {
                        let (ix,iy)=(x-ox,y-oy);
                        if name==expected[iy*stride+ix] {
                            cell.set_classic(art,&format!("craft_{prefix}{ix}_{iy}"),&self.palette)
                                .context("Millwright original wheel and service equipment")?;
                        }
                    }
                }
                cells.push(Some(cell));
            }
        }
        Ok(Some(Interior { sheet: None, cells }))
    }
}

#[cfg(test)]
mod medical_art_tests {
    use super::*;

    #[test]
    fn medical_native_rooms_have_distinct_drawings_on_existing_solid_cells() {
        let art = super::super::drawings().unwrap();
        let mut named = std::collections::BTreeSet::new();
        for room in MED_ROOMS.iter() {
            let width = usize::from(room.width());
            let blocks = room.blocks().unwrap();
            let projection = room.project(art, "house", width, &blocks).unwrap().unwrap();
            assert_eq!(projection.cells.len(), blocks.len() * 4);
            for raw in room.rows.iter().flat_map(|r| r.split_ascii_whitespace()) {
                if raw.starts_with("Med") {
                    let tile = art.tiles.get(raw).unwrap();
                    for y in 0..2 {
                        for x in 0..2 {
                            tile.glyph(x, y).unwrap();
                        }
                    }
                    assert!(named.insert(raw), "unexpected reused device art {raw}");
                }
            }
        }
        assert_eq!(named.len(), 128);
        assert!(named.contains("MedFabPickPlaceA"));
        assert!(named.contains("MedFabSealedChamberA"));
        assert!(named.contains("MedPulseExplodedCaseA"));
    }
}

#[cfg(test)]
mod logging_museum_art_tests {
    use super::*;
    #[test]
    fn logging_museum_exhibits_match_exact_native_case_ownership() -> Result<()> {
        let art = super::super::drawings()?;
        let room = plan("MnGrandRapidsLoggingMuseum").expect("native museum");
        let blocks = room.blocks()?;
        assert_eq!((room.width(), room.height()), (7, 6));
        assert_eq!(room.signs.iter().map(|s| s.at).collect::<Vec<_>>(), [[2, 3], [10, 3]]);
        assert_eq!(room.quest.as_ref().unwrap().item, "HARD_STONE");
        let projection = room.project(art, "house", 7, &blocks)?.unwrap();
        let mut changed = 0;
        for (i, cell) in projection.cells.iter().enumerate() {
            let cell = cell.unwrap();
            if cell.classic().name.starts_with("craft_") {
                let (x, y) = (i % 14, i / 14);
                assert!((2..4).contains(&y) && ((2..6).contains(&x) || (8..12).contains(&x)));
                assert_eq!(cell.block, 0x0a);
                assert_eq!(cell.classic().name, format!("craft_{}", cell.name));
                assert!(cell.classic().glyphs() != cell.glyphs());
                changed += 1;
            }
        }
        assert_eq!(changed, 16);
        let mut wrong = blocks.clone();
        wrong[0] ^= 1;
        assert!(room.project(art, "house", 7, &wrong)?.is_none());
        Ok(())
    }
}
#[cfg(test)]
mod weather_station_art_tests {
    use super::*;
    #[test]
    fn falls_weather_instruments_keep_original_quest_cells_and_all_24_native_sources() -> Result<()> {
        let art=super::super::drawings()?;
        let room=plan("MnInternationalFallsWeatherStation").expect("actual station");
        let blocks=room.blocks()?;
        assert_eq!((room.width(),room.height()),(6,5));
        assert_eq!(room.signs.iter().map(|s|s.at).collect::<Vec<_>>(),[[2,3],[8,3]]);
        assert_eq!(room.quest.as_ref().unwrap().item,"MAX_ELIXER");
        let projection=room.project(art,"house",6,&blocks)?.unwrap();
        let mut changed=0;
        for (i,cell) in projection.cells.iter().enumerate() {
            let cell=cell.unwrap();
            if cell.classic().name.starts_with("craft_") {
                let (x,y)=(i%12,i/12);
                assert!(((2..=3).contains(&y)&&(2..=9).contains(&x)) || ((6..=7).contains(&y)&&((2..=3).contains(&x)||(8..=9).contains(&x))));
                assert_eq!(cell.block,0x0a);
                assert_eq!(cell.classic().name,format!("craft_{}",cell.name));
                assert_ne!(cell.classic().glyphs(),cell.glyphs());
                changed+=1;
            }
        }
        assert_eq!(changed,24);
        let mut wrong=blocks.clone();wrong[0]^=1;
        assert!(room.project(art,"house",6,&wrong)?.is_none());
        Ok(())
    }
}

#[cfg(test)]
mod warming_house_art_tests {
    use super::*;
    #[test]
    fn falls_warming_house_art_keeps_all_sixteen_native_furniture_cells_and_sign() -> Result<()> {
        let art=super::super::drawings()?;
        let room=plan("MnInternationalFallsWarmingHouse").expect("warming house");
        let blocks=room.blocks()?;
        assert_eq!((room.width(),room.height()),(5,5));
        assert_eq!(room.signs.iter().map(|s|s.at).collect::<Vec<_>>(),[[2,7]]);
        assert_eq!(room.residents.iter().map(|r|r.at).collect::<Vec<_>>(),[[4,4]]);
        let projection=room.project(art,"house",5,&blocks)?.unwrap();
        let mut changed=0;
        for (i,cell) in projection.cells.iter().enumerate() {
            let cell=cell.unwrap();
            if cell.classic().name.starts_with("craft_Warm") {
                let (x,y)=(i%10,i/10);
                assert!(((2..=3).contains(&x)&&((2..=3).contains(&y)||(6..=7).contains(&y)))||
                    ((6..=7).contains(&x)&&(2..=5).contains(&y)));
                assert_eq!(cell.block,0x0a);
                assert_ne!(cell.classic().glyphs(),cell.glyphs());
                changed+=1;
            }
        }
        assert_eq!(changed,16);
        let mut wrong=blocks.clone();wrong[0]^=1;
        assert!(room.project(art,"house",5,&wrong)?.is_none());
        Ok(())
    }
}
#[cfg(test)]
mod tackle_shop_art_tests {
    use super::*;
    #[test]
    fn falls_tackle_shop_distinct_displays_keep_native_sign_and_five_stock_items() -> Result<()> {
        let art=super::super::drawings()?;
        let room=plan("MnInternationalFallsTackleShop").expect("tackle shop");
        let blocks=room.blocks()?;
        assert_eq!((room.width(),room.height()),(6,5));
        assert_eq!(room.signs.iter().map(|s|s.at).collect::<Vec<_>>(),[[2,3]]);
        assert_eq!(room.residents.iter().map(|r|r.at).collect::<Vec<_>>(),[[6,4]]);
        let shop=room.shop.as_ref().unwrap();
        assert_eq!(shop.id,"MART_MN_FALLS_TACKLE");
        assert_eq!(shop.stock,["GREAT_BALL","LURE_BALL","SUPER_REPEL","ESCAPE_ROPE","ICE_HEAL"]);
        let projection=room.project(art,"house",6,&blocks)?.unwrap();
        let mut changed=0;
        for (i,cell) in projection.cells.iter().enumerate() {
            let cell=cell.unwrap();
            if cell.classic().name.starts_with("craft_Tackle") {
                let (x,y)=(i%12,i/12);
                assert!(((2..=3).contains(&y)&&(2..=9).contains(&x))||
                    ((6..=7).contains(&y)&&((2..=3).contains(&x)||(8..=9).contains(&x))));
                assert_eq!(cell.block,0x0a);
                assert_ne!(cell.classic().glyphs(),cell.glyphs());
                changed+=1;
            }
        }
        assert_eq!(changed,24);
        let rod=projection.cells[2*12+4].unwrap();
        let lure=projection.cells[6*12+2].unwrap();
        assert_eq!(rod.name,lure.name);
        assert_ne!(rod.classic().glyphs(),lure.classic().glyphs());
        let mut wrong=blocks.clone();wrong[0]^=1;
        assert!(room.project(art,"house",6,&wrong)?.is_none());
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn river_cabin_fixtures_preserve_released_fish_sign_and_lure_reward() -> Result<()> {
    let art=super::drawings()?;
    let room=plan("MnGrandRapidsRiverCabin").expect("river cabin");
    let blocks=room.blocks()?;
    assert_eq!((room.width(),room.height()),(5,5));
    assert_eq!(room.signs[0].at,[2,3]);
    assert_eq!(room.residents[0].at,[4,4]);
    assert_eq!(room.quest.as_ref().unwrap().item,"LURE_BALL");
    assert_eq!(room.quest.as_ref().unwrap().claimed,"EVENT_MN_NORTH_RIVER_LURE");
    let projection=room.project(art,"house",5,&blocks)?.unwrap();
    let mut changed=0;
    for (i,cell) in projection.cells.iter().enumerate() {
        let cell=cell.unwrap();
        if cell.classic().name.starts_with("craft_River") {
            let (x,y)=(i%10,i/10);
            assert!(((2..=3).contains(&x)&&((2..=3).contains(&y)||(6..=7).contains(&y))) ||
                ((6..=7).contains(&x)&&(2..=5).contains(&y)));
            assert_eq!(cell.block,0x0a);
            assert_ne!(cell.classic().glyphs(),cell.glyphs());
            changed+=1;
        }
    }
    assert_eq!(changed,16);
    let mut wrong=blocks.clone();wrong[0]^=1;
    assert!(room.project(art,"house",5,&wrong)?.is_none());
    Ok(())
}

#[cfg(test)]
#[test]
fn mille_lacs_bathymetric_exhibit_keeps_actual_sonar_and_shop() -> Result<()> {
    let art=super::drawings()?;
    let room=plan("MnWcnMilleLacsObservatory").expect("lake observatory");
    let blocks=room.blocks()?;
    assert_eq!((room.width(),room.height()),(8,6));
    assert_eq!(room.signs.iter().map(|s|s.at).collect::<Vec<_>>(),[[6,5],[12,3]]);
    assert_eq!(room.residents.iter().map(|r|r.at).collect::<Vec<_>>(),[[8,7],[11,8]]);
    assert_eq!(room.shop.as_ref().unwrap().id,"MART_WCN_MILLE");
    let projection=room.project(art,"house",8,&blocks)?.unwrap();
    let mut changed=0;
    for (i,cell) in projection.cells.iter().enumerate() {
        let cell=cell.unwrap();
        if cell.classic().name.starts_with("craft_MilleRelief") {
            let (x,y)=(i%16,i/16);
            assert!((4..=9).contains(&x)&&(2..=5).contains(&y));
            assert_eq!(cell.block,0x0a);
            assert_ne!(cell.classic().glyphs(),cell.glyphs());
            changed+=1;
        }
    }
    assert_eq!(changed,24);
    let mut wrong=blocks.clone();wrong[0]^=1;
    assert!(room.project(art,"house",8,&wrong)?.is_none());
    Ok(())
}

#[cfg(test)]
#[test]
fn brainerd_lockwork_displays_respect_original_signal_and_lock_signs() -> Result<()> {
    let art=super::drawings()?;
    let room=plan("MnWcnBrainerdLockworks").expect("Brainerd lockworks");
    let blocks=room.blocks()?;
    assert_eq!((room.width(),room.height()),(8,6));
    assert_eq!(room.signs.iter().map(|s|s.at).collect::<Vec<_>>(),[[3,3],[11,3]]);
    assert_eq!(room.residents.iter().map(|r|r.at).collect::<Vec<_>>(),[[8,5],[11,8]]);
    assert_eq!(room.shop.as_ref().unwrap().id,"MART_WCN_BRAINERD");
    let projection=room.project(art,"house",8,&blocks)?.unwrap();
    let mut changed=0;
    for (i,cell) in projection.cells.iter().enumerate() {
        let cell=cell.unwrap();
        if cell.classic().name.starts_with("craft_Brainerd_") {
            let (x,y)=(i%16,i/16);
            assert!(((2..=5).contains(&x)||(10..=13).contains(&x))&&(2..=3).contains(&y));
            assert_eq!(cell.block,0x0a);
            assert_ne!(cell.classic().glyphs(),cell.glyphs());
            changed+=1;
        }
    }
    assert_eq!(changed,16);
    let mut wrong=blocks.clone();wrong[0]^=1;
    assert!(room.project(art,"house",8,&wrong)?.is_none());
    Ok(())
}

#[cfg(test)]
#[test]
fn ely_native_outfitter_retains_portage_and_harness_signs() -> Result<()> {
    let art=super::drawings()?;
    let room=plan("MnWcnElyPortageWorkshop").expect("Ely portage workshop");
    let blocks=room.blocks()?;
    assert_eq!((room.width(),room.height()),(8,6));
    assert_eq!(room.signs.iter().map(|s|s.at).collect::<Vec<_>>(),[[3,3],[11,3]]);
    assert_eq!(room.residents.iter().map(|r|r.at).collect::<Vec<_>>(),[[8,5],[11,8]]);
    assert_eq!(room.shop.as_ref().unwrap().id,"MART_WCN_ELY");
    let projection=room.project(art,"house",8,&blocks)?.unwrap();
    let mut changed=0;
    for (i,cell) in projection.cells.iter().enumerate() {
        let cell=cell.unwrap();
        if cell.classic().name.starts_with("craft_Ely_") {
            let (x,y)=(i%16,i/16);
            assert!((((2..=5).contains(&x)||(10..=13).contains(&x))&&(2..=3).contains(&y)) ||
                ((2..=5).contains(&x)&&(6..=7).contains(&y)) ||
                ((12..=13).contains(&x)&&(6..=9).contains(&y)));
            assert_eq!(cell.block,0x0a);
            assert_ne!(cell.classic().glyphs(),cell.glyphs());
            changed+=1;
        }
    }
    assert_eq!(changed,32);
    let mut wrong=blocks.clone();wrong[0]^=1;
    assert!(room.project(art,"house",8,&wrong)?.is_none());
    Ok(())
}

#[cfg(test)]
#[test]
fn moorhead_grain_quality_displays_preserve_original_investigation() -> Result<()> {
    let art=super::drawings()?;
    let room=plan("MnWcnMoorheadGrainExchange").expect("grain exchange");
    let blocks=room.blocks()?;
    assert_eq!((room.width(),room.height()),(9,7));
    assert_eq!(room.signs.iter().map(|s|s.at).collect::<Vec<_>>(),[[5,3],[11,3]]);
    assert_eq!(room.residents.iter().map(|r|r.at).collect::<Vec<_>>(),[[8,6],[8,9]]);
    assert_eq!(room.shop.as_ref().unwrap().id,"MART_WCN_MOOR");
    let projection=room.project(art,"house",9,&blocks)?.unwrap();
    let mut changed=0;
    for (i,cell) in projection.cells.iter().enumerate() {
        let cell=cell.unwrap();
        if cell.classic().name.starts_with("craft_Moor_") {
            let (x,y)=(i%18,i/18);
            assert!((((2..=5).contains(&x)||(10..=13).contains(&x))&&(2..=3).contains(&y)) ||
                (((2..=3).contains(&x)||(14..=15).contains(&x))&&(4..=5).contains(&y)) ||
                (((2..=5).contains(&x)||(12..=15).contains(&x))&&(8..=9).contains(&y)));
            assert_eq!(cell.block,0x0a);
            assert_ne!(cell.classic().glyphs(),cell.glyphs());
            changed+=1;
        }
    }
    assert_eq!(changed,40);
    let mut wrong=blocks.clone();wrong[0]^=1;
    assert!(room.project(art,"house",9,&wrong)?.is_none());
    Ok(())
}

#[cfg(test)]
#[test]
fn marais_harbor_equipment_preserves_original_catch_and_buoy_signs() -> Result<()> {
    let art=super::drawings()?;
    let room=plan("MnWcnGrandMaraisHarborCooperative").expect("harbor co-op");
    let blocks=room.blocks()?;
    assert_eq!((room.width(),room.height()),(8,6));
    assert_eq!(room.signs.iter().map(|s|s.at).collect::<Vec<_>>(),[[3,3],[11,3]]);
    assert_eq!(room.residents.iter().map(|r|r.at).collect::<Vec<_>>(),[[8,5],[11,8]]);
    assert_eq!(room.shop.as_ref().unwrap().id,"MART_WCN_MARAIS");
    let projection=room.project(art,"house",8,&blocks)?.unwrap();
    let mut changed=0;
    for (i,cell) in projection.cells.iter().enumerate() {
        let cell=cell.unwrap();
        if cell.classic().name.starts_with("craft_Marais_") {
            let (x,y)=(i%16,i/16);
            assert!((((2..=5).contains(&x)||(10..=13).contains(&x))&&(2..=3).contains(&y)) ||
                (((2..=5).contains(&x)||(12..=13).contains(&x))&&(6..=7).contains(&y)) ||
                ((2..=3).contains(&x)&&(8..=9).contains(&y)));
            assert_eq!(cell.block,0x0a);
            assert_ne!(cell.classic().glyphs(),cell.glyphs());
            changed+=1;
        }
    }
    assert_eq!(changed,32);
    let mut wrong=blocks.clone();wrong[0]^=1;
    assert!(room.project(art,"house",8,&wrong)?.is_none());
    Ok(())
}

#[cfg(test)]
#[test]
fn millwright_model_preserves_native_repair_and_service_plates() -> Result<()> {
    let art=super::drawings()?;
    let room=plan("MnGrandRapidsMillwrightHall").expect("millwright hall");
    let blocks=room.blocks()?;
    assert_eq!((room.width(),room.height()),(6,5));
    assert_eq!(room.signs.iter().map(|s|s.at).collect::<Vec<_>>(),[[2,3],[4,3],[2,6]]);
    assert_eq!(room.residents.iter().map(|r|r.at).collect::<Vec<_>>(),[[5,4]]);
    assert!(room.shop.is_none());
    let projection=room.project(art,"house",6,&blocks)?.unwrap();
    let mut changed=0;
    for (i,cell) in projection.cells.iter().enumerate() {
        let cell=cell.unwrap();
        if cell.classic().name.starts_with("craft_Mill") {
            let (x,y)=(i%12,i/12);
            assert!((((2..=5).contains(&x)||(8..=9).contains(&x))&&(2..=3).contains(&y)) ||
                (((2..=3).contains(&x)||(8..=9).contains(&x))&&(6..=7).contains(&y)));
            assert_eq!(cell.block,0x0a);
            assert_ne!(cell.classic().glyphs(),cell.glyphs());
            changed+=1;
        }
    }
    assert_eq!(changed,20);
    let mut wrong=blocks.clone();wrong[0]^=1;
    assert!(room.project(art,"house",6,&wrong)?.is_none());
    Ok(())
}
