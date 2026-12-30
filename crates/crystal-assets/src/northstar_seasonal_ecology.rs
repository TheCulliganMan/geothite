//! Northstar's winter-active residents, based on each species' actual
//! life-history rather than assuming every Grass or Bug type is dormant.
//! Keep the native slot weight and level for each substitute.
use crystal_core::models::pokemon::PokemonSpecies;
use crystal_core::northstar::weather::Region;
use crystal_core::world::encounters::{TimeOfDay, WildEncounter};
use std::collections::{BTreeMap,BTreeSet};

// Caddis habits: sheltered caves and actual stream banks remain summer
// habitat. No random caddis on dry woods, roads, or distant terrain.
fn tesslarv_nursery(map:&str) -> bool {
    matches!(map, "MnR01C00R00" | "MnR03C00R00" | "MnR08C00R01"
        | "MnMilleLacs" | "MnMaraisCedarApproach" | "MnMississippiConfluenceC00R00"
        | "MnMississippiLowerWoodsC01R00" | "MnMississippiUpstreamWoodsC00R00"
        | "MnR11C00R00")
}
fn dormant(id:&str)->bool {
    matches!(id,
        // Fresh foliage/seeds, soft-rooted flora, wetland plants.
        "BERRYBOO"|"BLUESTIP"|"BURRBUD"|"BURROOT"|"CRISPIP"|"MARSHRACK"|
        "RAKEHORN"|"REEDRAFT"|"RICELING"|"SHEDSTAG"|"SLIPPERINA"|"STEMBOLT"|
        "TAPACITOR"|"VELVAWN"|"WADEBUD"|"ZIZALITH"|"OATLET"|"PODLET"|
        // Surface-active insects. Native caves and fishing are independent.
        "BARRICANT"|"CLICKIT"|"CLINKLAW"|"DEWDANT"|"HATCHRUSH"|"MAYQUIP"|
        "MIDGEBIT"|"MOTHOSAIC"|"PATCHEBEE"|"PUPUMP"|"RONDIVE"|"RUSTLEBEE"|
        "SILKSOD"|"SKEETEREX"|"TESSLARV"|"TRAPNACK"|"TUSSNIP"|"WINDHOPPER"|
        "WRIGGLET"|"FLOSSAIL"|
        // Frogs/turtles/mud burrowers retreat beneath water/soil.
        "CHORIP"|"CHOIRBOG"|"MUDNIP"|"BANKMAW")
}
type Candidate=(&'static str,u8);
const RIVER: &[Candidate]= &[("FLURRIT",1),("PIPBOOM",1),("BRISTUB",1),("SNOWPIP",1),
    ("CROOKIT",1),("PASQUIB",1),("HISSIP",1),("SQUALLFIN",18),("HARESKIFT",28),
    ("LATCHQUILL",28),("THAWBONNET",22)];
const PRAIRIE: &[Candidate]= &[("FLURRIT",1),("DRIFTPEG",1),("SNOWPIP",1),("CURDLET",1),
    ("SODCALF",1),("PASQUIB",1),("SQUALLFIN",18),("FENCICLE",24),("HARESKIFT",28),
    ("THAWBONNET",22)];
const CITIES: &[Candidate]= &[("SNOWPIP",1),("DRIFTPEG",1),("SCRAPLOW",1),("FLURRIT",1),
    ("CHISLET",1),("PUCKLET",1),("SKATUFF",22),("FENCICLE",24),("PLOWZER",32),
    ("SQUALLFIN",18)];
const LAKES: &[Candidate]= &[("SNOWPIP",1),("FLURRIT",1),("SKIMNYMPH",1),("PASQUIB",1),
    ("DRIFTPEG",1),("SQUALLFIN",18),("HARESKIFT",28),("RIMEFOIL",28),("FENCICLE",24),
    ("THAWBONNET",22)];
const PINES: &[Candidate]= &[("TRAILPUP",1),("FLURRIT",1),("PIPBOOM",1),("PASQUIB",1),
    ("BRISTUB",1),("CROOKIT",1),("HARESKIFT",28),("LATCHQUILL",28),("WAYWOLF",36),
    ("THAWBONNET",22),("VERNACAPE",40)];
const SUPERIOR: &[Candidate]= &[("SNOWPIP",1),("FLURRIT",1),("AGATOT",1),("PASQUIB",1),
    ("TRAILPUP",1),("SQUALLFIN",18),("TALURSA",28),("HARESKIFT",28),("BANDRAKE",24),
    ("THAWBONNET",22),("WAYWOLF",36)];
const RANGE: &[Candidate]= &[("DRIFTPEG",1),("SCRAPLOW",1),("HATCHIT",1),("FLURRIT",1),
    ("AGATOT",1),("FENCICLE",24),("PLOWZER",32),("SQUALLFIN",18),("BANDRAKE",24),
    ("HARESKIFT",28)];
const BOUNDARY: &[Candidate]= &[("SNOWPIP",1),("FLURRIT",1),("TRAILPUP",1),("DRIFTPEG",1),
    ("PASQUIB",1),("CROOKIT",1),("SQUALLFIN",18),("FENCICLE",24),("HARESKIFT",28),
    ("WAYWOLF",36),("THAWBONNET",22),("VERNACAPE",40)];
const NOCTURNAL:&[Candidate]= &[("OWLETCH",1),("CROOKIT",1),("HOLLOWL",18),("GLOAMOWL",36)];
// Open water/woodland neighbors outside the remaining caddis nurseries.
// These are ordinary species, not restricted starters or story rewards.
const RIVER_GREEN:&[Candidate]= &[("CHORIP",1),("MUDNIP",1),("BRISTUB",1),("HISSIP",1),
    ("BURROWBILL",1),("DARTDUCK",16),("MAYQUIP",1),("POTHOLLOW",24)];
const PRAIRIE_GREEN:&[Candidate]= &[("NIBBIN",1),("PIPBOOM",1),("CLICKIT",1),("SODCALF",1),
    ("CACHEEK",18),("TUSSNIP",1),("KNOTLET",1)];
const LAKES_GREEN:&[Candidate]= &[("TAPDUCK",1),("SNUGSLUG",1),("CHORIP",1),("LOOBIT",1),
    ("MAYQUIP",1),("WRIGGLET",1),("DARTDUCK",16),("RONDIVE",24)];
const PINES_GREEN:&[Candidate]= &[("PIPBOOM",1),("PINIT",1),("BRISTUB",1),("TRAILPUP",1),
    ("CROOKIT",1),("OWLETCH",1),("LATCHQUILL",28),("SILKSOD",12)];
const SUPERIOR_GREEN:&[Candidate]= &[("AGATOT",1),("CUBLUFF",1),("PIPBOOM",1),("BRISTUB",1),
    ("PINIT",1),("HISSIP",1),("BANDRAKE",24),("TALURSA",28)];
fn winter_pool(region:Region)->&'static [Candidate] {
    match region {Region::River=>RIVER,Region::Prairie=>PRAIRIE,Region::Cities=>CITIES,
        Region::Lakes=>LAKES,Region::Pines=>PINES,Region::Superior=>SUPERIOR,
        Region::Range=>RANGE,Region::Boundary=>BOUNDARY}
}
fn green_pool(region:Region)->&'static [Candidate] {
    match region {Region::River|Region::Cities=>RIVER_GREEN,Region::Prairie=>PRAIRIE_GREEN,
        Region::Lakes=>LAKES_GREEN,Region::Pines|Region::Boundary=>PINES_GREEN,
        Region::Superior|Region::Range=>SUPERIOR_GREEN}
}
fn basin_region(map:&str,region:Region)->Region {
    // Region::of labels the Mississippi's forest offshoots River by design,
    // but Mankato/Metro wetland submaps need corresponding same watershed.
    if map.contains("Mississippi") {Region::River}
    else if map.contains("LayeredFen")||map.contains("MilleLacs"){Region::Lakes}
    else {region}
}
fn pick(pool:&[Candidate], seed:usize,level:u8,used:&BTreeSet<String>,
    species:&BTreeMap<String,PokemonSpecies>)->Option<&'static str> {
    if pool.is_empty(){return None}
    (0..pool.len()).filter_map(|i| {
        let (id,min)=pool[(i+seed)%pool.len()];
        (level>=min && !used.contains(id) && species.contains_key(id)).then_some(id)
    }).next()
}
pub(super) fn curate(slots:&mut[WildEncounter],map:&str,region:Region,time:TimeOfDay,
    snow:bool,species:&BTreeMap<String,PokemonSpecies>)->bool {
    if slots.len()!=7 || !map.starts_with("Mn"){return false}
    let region=basin_region(map,region);
    let seed=map.bytes().fold(0u32,|h,c|h.wrapping_mul(31).wrapping_add(u32::from(c)));
    let time_seed=match time {TimeOfDay::Morning=>0,TimeOfDay::Day=>3,TimeOfDay::Night=>7};
    let mut changed=false;
    let mut keep_tesslarv=None;
    if !snow && tesslarv_nursery(map) {
        // Relocate its original encounter including its original level;
        // do not invent a too-early evolved slot or discard the resident.
        if let Some(i)=slots.iter().rposition(|e|e.species=="TESSLARV") {
            let dest=i.max(3);
            if i!=dest {slots.swap(i,dest);changed=true;}
            keep_tesslarv=Some(dest);
        }
    }
    let mut used:BTreeSet<_>=slots.iter().filter(|e|!snow||!dormant(&e.species))
        .map(|e|e.species.clone()).collect();
    // Seven exact native weighted slots (30/30/20/10/5/4/1). Keep
    // original level range, all story flags, RNG order and total rates.
    for (i,slot) in slots.iter_mut().enumerate() {
        if !snow && (slot.species!="TESSLARV"||keep_tesslarv==Some(i)){continue}
        if snow && !dormant(&slot.species){continue}
        let n=seed.wrapping_add(time_seed).wrapping_add((i*3) as u32) as usize;
        let pool=if snow {winter_pool(region)} else {green_pool(region)};
        // Night forest residents use their own niche rather than treating
        // winter as a blanket swap to the same Ice type everywhere.
        let nocturnal=snow && time==TimeOfDay::Night && matches!(region,Region::Pines|Region::Lakes|Region::Boundary|Region::River) && i%3==1;
        let replacement=(if nocturnal {pick(NOCTURNAL,n,slot.level,&used,species)}else{None})
            .or_else(||pick(pool,n,slot.level,&used,species))
            .or_else(||pick(pool,n,slot.level,&BTreeSet::new(),species));
        if let Some(id)=replacement {
            if slot.species!=id {slot.species=id.to_owned();used.insert(id.to_owned());changed=true;}
        }
    }
    // Own-map winter morning catch for Snow Rider Sten's level-42
    // Rimeguard. The east section's reviewed rare Fencicle@47 means its
    // duplicate-avoidance pool cannot supply the older Fencicle@42 receipt.
    // Exchange precisely these two west-section winter identities; the
    // daytime Pitchwick@42 and every green encounter stay intact. Keep the
    // original level and probability of all seven native slots.
    if snow && map == "MnR20C00R00" && time == TimeOfDay::Morning
        && slots[0].species == "PITCHWICK" && slots[0].level == 42
        && slots[3].species == "FENCICLE" && slots[3].level == 45
    {
        slots[0].species = "FENCICLE".to_owned();
        slots[3].species = "PITCHWICK".to_owned();
        changed = true;
    }
    // Mille Lacs and its Route 18 approach are a standing-water winter
    // basin, not an open creek. The lake leeches cannot feed on exposed
    // frozen ground; leave their green-season and fish/water origins alone.
    // Give these exact native shore slots to ice-territory residents
    // instead of repeating the common northern snow birds and hares.
    let frozen_shore: &[(usize,&str,u8,&str)] = match (snow, time, map) {
        (true, TimeOfDay::Night, "MnMilleLacs") => &[(5, "LEECHURGE", 34, "SKATUFF")],
        (true, TimeOfDay::Night, "MnR18C00R00") => &[(2, "LEECHIMP", 31, "PUCKLET")],
        // The Route 7 lake approach and Route 8 Headwaters standing basins
        // likewise freeze, unlike the flowing Mississippi. Every replacement
        // is already a winter resident in these connected route sections:
        // Fencicle (R7 day / R8 day), Hollowl (R7/R8 night), Driftpeg (R8
        // morning), Hareskift (same R8 east morning) and Rimefoil (R8 night).
        // Only these original leech-bearing ground slots are changed, never
        // the local peat-pump zone, green tables, actual water or rod catches.
        (true, TimeOfDay::Night, "MnR07C00R01") => &[(2, "LEECHIMP", 31, "FENCICLE")],
        (true, TimeOfDay::Night, "MnR08C00R00") => &[(0, "LEECHURGE", 31, "HOLLOWL")],
        (true, TimeOfDay::Morning, "MnR08C01R01") => &[(5, "LEECHIMP", 35, "DRIFTPEG")],
        (true, TimeOfDay::Night, "MnR08C01R01") => &[
            (0, "LEECHIMP", 31, "HARESKIFT"), (4, "LEECHURGE", 35, "RIMEFOIL"),
        ],
        _ => &[],
    };
    for &(index, before, level, after) in frozen_shore {
        if slots[index].species == before && slots[index].level == level
            && species.contains_key(after) && !slots.iter().any(|slot|slot.species == after)
        {
            slots[index].species = after.to_owned();
            changed = true;
        }
    }
    // Sugarbeet taproots are dormant under snow, like their evolved
    // Tapacitor. Preserve every previously curated winter resident: make
    // this one additional species correction AFTER the ordinary winter
    // pass, so reserving its replacement cannot cascade into other slots.
    // The same regional winter pool, level floor and unused-species-first
    // policy applies (prairie calves, snow fences/buntings and cold city
    // residents). Green ground, rods, swarms and cave encounters are intact.
    if snow {
        let mut used: BTreeSet<_> = slots.iter().map(|e| e.species.clone()).collect();
        let pool = winter_pool(region);
        for (i, slot) in slots.iter_mut().enumerate() {
            if slot.species != "ZAPSAP" {
                continue;
            }
            let n = seed.wrapping_add(time_seed).wrapping_add((i * 3) as u32) as usize;
            if let Some(id) = pick(pool, n, slot.level, &used, species)
                .or_else(|| pick(pool, n, slot.level, &BTreeSet::new(), species))
            {
                slot.species = id.to_owned();
                used.insert(id.to_owned());
                changed = true;
            }
        }
    }
    changed
}
