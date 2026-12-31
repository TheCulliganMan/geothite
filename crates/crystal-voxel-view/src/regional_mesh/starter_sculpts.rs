//! Original Blender starter sculpts evaluated into the exact existing
//! regional skin. Art palette weights are independent of normal/shiny bank.
use super::{BODY, CREST, HEAD, LEFT, LEFT_TIP, Model, RIGHT, RIGHT_CREST, RIGHT_TIP};
use crate::regional_species::{BRUSH, EYES, JAW, LEFT_BROW, LEFT_FOOT, LEFT_HIND, RIGHT_BROW, RIGHT_FOOT, RIGHT_HIND};
use bevy::prelude::Vec3;

#[derive(serde::Deserialize)]
struct Asset {
    schema: u8,
    parts: Vec<Part>,
}
#[derive(serde::Deserialize)]
struct Part {
    species: String,
    name: String,
    joint: String,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    pigments: Vec<[f32; 3]>,
    indices: Vec<u32>,
}
static ART: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/starter-sculpts.json"
    ))
    .expect("checked native starter sculpts");
    assert_eq!(a.schema, 1);
    a
});

static EVOLUTIONS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/starter-evolutions.json"
    ))
    .expect("checked native starter evolutions");
    assert_eq!(a.schema, 1);
    a
});

static LOOBIT_FAMILY: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/loobit-family.json"
    ))
    .expect("checked native Loobit family");
    assert_eq!(a.schema, 1);
    a
});
static MOOSE: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/moose-family.json"
    ))
    .expect("checked native moose family");
    assert_eq!(a.schema, 1);
    a
});

static BEARS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/bear-family.json"
    ))
    .expect("checked native bear family");
    assert_eq!(a.schema, 1);
    a
});

static WOLVES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/wolf-family.json"
    ))
    .expect("checked native wolf family");
    assert_eq!(a.schema, 1);
    a
});

static KETTLURK: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/kettlurk-guardian.json"
    ))
    .expect("checked native Split Rock current guardian");
    assert_eq!(a.schema, 1);
    a
});

static RHYTHM: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/rhythm-family.json"
    ))
    .expect("checked native rhythm helpers");
    assert_eq!(a.schema, 1);
    a
});

static VERDIGRIM: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/verdigrim-guardian.json"
    ))
    .expect("checked native float-copper guardian");
    assert_eq!(a.schema, 1);
    a
});

static PINES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/pine-family.json"
    ))
    .expect("checked native pine seed and lantern guardians");
    assert_eq!(a.schema, 1);
    a
});

static STURGEON: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/sturgeon-family.json"
    ))
    .expect("checked native sturgeon guardians");
    assert_eq!(a.schema, 1);
    a
});

static BUNTINGS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/bunting-family.json"
    ))
    .expect("checked native snow bunting family");
    assert_eq!(a.schema, 1);
    a
});

static SEED_CHEEKS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/seed-cheek-family.json"
    ))
    .expect("checked original seed-cheek family");
    assert_eq!(a.schema, 1);
    a
});

static MILKWEED: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/milkweed-family.json"
    ))
    .expect("checked original milkweed drift family");
    assert_eq!(a.schema, 1);
    a
});

static CHORUS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/chorus-family.json"
    ))
    .expect("checked original chorus frog family");
    assert_eq!(a.schema, 1);
    a
});
static ANTS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/ant-family.json"
    ))
    .expect("checked original native cloud ant family");
    assert_eq!(a.schema, 1);
    a
});

static MOSQUITOES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/mosquito-family.json"
    ))
    .expect("checked original native cloud mosquito family");
    assert_eq!(a.schema, 1);
    a
});

static QUILL_BRACE: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/quill-brace-family.json"
    ))
    .expect("checked original quill brace family");
    assert_eq!(a.schema, 1);
    a
});
static RICE: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/rice-family.json"
    ))
    .expect("checked original cloud-authored native rice family");
    assert_eq!(a.schema, 1);
    a
});

static TAG_DUCKS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/tag-duck-family.json"
    ))
    .expect("checked original tag duck family");
    assert_eq!(a.schema, 1);
    a
});
static SOFTSHELLS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/softshell-family.json"
    )).expect("checked original cloud native softshell family");
    assert_eq!(a.schema, 1);
    a
});
static LURES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/lure-family.json"
    )).expect("checked original cloud native lure family");
    assert_eq!(a.schema, 1);
    a
});

static BEETS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/beet-family.json"
    )).expect("checked original cloud native beet family");
    assert_eq!(a.schema, 1);
    a
});

static MAYFLY_HATCH: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/mayfly-hatch-family.json"
    ))
    .expect("checked original Mississippi mayfly hatch family");
    assert_eq!(a.schema, 1);
    a
});
static WRIGGLERS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/wrigglet-family.json"
    )).expect("checked original cloud native wriggler family");
    assert_eq!(a.schema, 1);
    a
});
static MOSQUITAN: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/mosquitan-guardian.json"
    )).expect("checked original cloud native marsh adult");
    assert_eq!(a.schema, 1);
    a
});
static OAKS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/oak-family.json"
    )).expect("checked original cloud native oak family");
    assert_eq!(a.schema, 1);
    a
});
static CURDS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/curd-family.json"
    ))
    .expect("checked original State Fair curd family");
    assert_eq!(a.schema, 1);
    a
});
static OWLS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/owl-family.json")).expect("checked original native owl-family");
    assert_eq!(a.schema, 1);
    a
});
static HARES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/hare-family.json")).expect("checked original native hare-family");
    assert_eq!(a.schema, 1);
    a
});
static CRAYFISH: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/crayfish-family.json")).expect("checked original native crayfish-family");
    assert_eq!(a.schema, 1);
    a
});
static TACTUNNEL: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/tactunnel.json")).expect("checked original native tactunnel");
    assert_eq!(a.schema, 1);
    a
});
static PRAIRIE_DRUMS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/prairie-drum-family.json"
    ))
    .expect("checked original Minnesota prairie drumming family");
    assert_eq!(a.schema, 1);
    a
});
static FENCES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/fence-family.json")).expect("checked original native fence-family");
    assert_eq!(a.schema, 1);
    a
});
static BANK_SWALLOWS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/bank-swallow-family.json")).expect("checked original native bank-swallow-family");
    assert_eq!(a.schema, 1);
    a
});
static BLUESTEM: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/bluestem-family.json"
    ))
    .expect("checked original Minnesota bluestem dueling family");
    assert_eq!(a.schema, 1);
    a
});
static SKIPPERS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/skip-family.json")).expect("checked original native skip-family");
    assert_eq!(a.schema, 1);
    a
});
static PRAIRIE_HAWKS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/prairie-hawk-family.json")).expect("checked original native prairie-hawk-family");
    assert_eq!(a.schema, 1);
    a
});
static BISON: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/bison-family.json"
    ))
    .expect("checked original Minnesota bison family");
    assert_eq!(a.schema, 1);
    a
});
static BEES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/bee-family.json")).expect("checked original native bee-family");
    assert_eq!(a.schema, 1);
    a
});
static HOPPERS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/hopper-family.json")).expect("checked original native hopper-family");
    assert_eq!(a.schema, 1);
    a
});
static MILL_SPIRITS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/mill-spirit-family.json"
    ))
    .expect("checked original Minnesota grain mill spirit family");
    assert_eq!(a.schema, 1);
    a
});
static DRAGONFLIES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/dragonfly-family.json")).expect("checked original native dragonfly family");
    assert_eq!(a.schema, 1);
    a
});
static TWINE_DRAGONS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/twine-dragon-family.json"
    ))
    .expect("checked original Minnesota twine dragon family");
    assert_eq!(a.schema, 1);
    a
});
static VERGLOOM: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/vergloom.json")).expect("checked original native legendary moss cryptid");
    assert_eq!(a.schema, 1);
    a
});
static MIRAGES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/mirage-family.json")).expect("checked original native optical mirage family");
    assert_eq!(a.schema, 1);
    a
});
static BADGERS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/badger-family.json"
    ))
    .expect("checked original Minnesota earth-shear badger family");
    assert_eq!(a.schema, 1);
    a
});
static AURORAS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/aurora-family.json")).expect("checked original native aurora family");
    assert_eq!(a.schema, 1);
    a
});
static PENDULOP: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/pendulop.json"
    ))
    .expect("checked original Minnesota pendulum mouse");
    assert_eq!(a.schema, 1);
    a
});
static BUTTER: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/butter-family.json")).expect("checked original native butter-family");
    assert_eq!(a.schema, 1);
    a
});
static HAUNTED_TIMBER: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/haunted-timber-family.json")).expect("checked original native haunted-timber-family");
    assert_eq!(a.schema, 1);
    a
});
static APPLES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/apple-family.json"
    ))
    .expect("checked original Minnesota crisp apple family");
    assert_eq!(a.schema, 1);
    a
});
static POPCORN: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/popcorn-family.json")).expect("checked original native popcorn family");
    assert_eq!(a.schema, 1);
    a
});
static SNOWPLOW_BEASTS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/snowplow-family.json")).expect("checked original native snowplow beasts");
    assert_eq!(a.schema, 1);
    a
});
static GRIDDLE_CAKES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/griddle-cake-family.json"
    ))
    .expect("checked original Minnesota griddle cake family");
    assert_eq!(a.schema, 1);
    a
});
static COOKIES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/cookie-family.json")).expect("checked original native cookie family");
    assert_eq!(a.schema, 1);
    a
});
static SLUDGESKI: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/sludgeski.json")).expect("checked original native slush beast");
    assert_eq!(a.schema, 1);
    a
});
static BERRY_MUFFINS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/berry-muffin-family.json"
    ))
    .expect("checked original Minnesota berry muffin family");
    assert_eq!(a.schema, 1);
    a
});
static HOTDISH: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/hotdish-family.json")).expect("checked original native hotdish family");
    assert_eq!(a.schema, 1);
    a
});
static PEAT_CLINKERS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/peat-clinker-family.json"
    ))
    .expect("checked original Minnesota peat clinker family");
    assert_eq!(a.schema, 1);
    a
});
static KENSIGARD: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../models/northstar_species/kensigard.json"
    ))
    .expect("checked original Minnesota runestone guardian");
    assert_eq!(a.schema, 1);
    a
});
static BITTERRY: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/bitterry.json")).expect("checked original native bitterry");
    assert_eq!(a.schema, 1);
    a
});
static HOCKEY_ICE: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!("../../models/northstar_species/hockey-family.json")).expect("checked original native hockey-family");
    assert_eq!(a.schema, 1);
    a
});
pub(super) fn append(m: &mut Model, species: &str) {
    let asset = if matches!(species, "pouchid" | "kindlit" | "birchit") {
        &*ART
    } else if matches!(species, "loobit" | "yodeloon" | "reverloon") {
        &*LOOBIT_FAMILY
    } else if matches!(species, "wadebud" | "rakehorn" | "marshrack") {
        &*MOOSE
    } else if matches!(species, "cubluff" | "talursa") {
        &*BEARS
    } else if matches!(species, "trailpup" | "pathfang" | "waywolf") {
        &*WOLVES
    } else if species == "kettlurk" {
        &*KETTLURK
    } else if matches!(species, "pipulse" | "cadenset" | "valorythm") {
        &*RHYTHM
    } else if species == "verdigrim" {
        &*VERDIGRIM
    } else if matches!(species, "pinit" | "pitchwick" | "pyropine") {
        &*PINES
    } else if matches!(species, "scutlet" | "barbelisk") {
        &*STURGEON
    } else if species == "kensigard" {
        &*KENSIGARD
    } else if matches!(species, "emberm" | "smoulden" | "cinderfen") {
        &*PEAT_CLINKERS
    } else if matches!(species, "berryboo" | "muffiend") {
        &*BERRY_MUFFINS
    } else if matches!(species, "flapip" | "stackajack") {
        &*GRIDDLE_CAKES
    } else if matches!(species, "crispip" | "cidermaw") {
        &*APPLES
    } else if species == "pendulop" {
        &*PENDULOP
    } else if matches!(species, "settkit" | "braclaw" | "riftmaul") {
        &*BADGERS
    } else if matches!(species, "knotlet" | "lasserp" | "knotitan") {
        &*TWINE_DRAGONS
    } else if matches!(species, "oatlet" | "millimp" | "flourgeist") {
        &*MILL_SPIRITS
    } else if matches!(species, "sodcalf" | "rumblehide" | "thundraze") {
        &*BISON
    } else if matches!(species, "bluestip" | "stembolt" | "prairion") {
        &*BLUESTEM
    } else if matches!(species, "pipboom" | "boomruff" | "prairondo") {
        &*PRAIRIE_DRUMS
    } else if matches!(species, "curdlet" | "squeakurd") {
        &*CURDS
    } else if matches!(species, "mayquip" | "hatchrush") {
        &*MAYFLY_HATCH
    } else if matches!(species, "tapduck" | "dartduck" | "greytag") {
        &*TAG_DUCKS
    } else if matches!(species, "bristub" | "latchquill") {
        &*QUILL_BRACE
    } else if matches!(species, "chorip" | "choirbog") {
        &*CHORUS
    } else if matches!(species, "podlet" | "flossail" | "parafloss") {
        &*MILKWEED
    } else if matches!(species, "nibbin" | "cacheek" | "furrowbank") {
        &*SEED_CHEEKS
    } else if matches!(species, "riceling" | "reedraft" | "zizalith") {
        &*RICE
    } else if matches!(species, "zapsap" | "tapacitor" | "beetynamo") {
        &*BEETS
    } else if matches!(species, "hissip" | "crosspout" | "contrakett") {
        &*SOFTSHELLS
    } else if matches!(species, "trollure" | "crappeller") {
        &*LURES
    } else if matches!(species, "wrigglet" | "pupump") {
        &*WRIGGLERS
    } else if species == "mosquitan" {
        &*MOSQUITAN
    } else if matches!(species, "burrbud" | "burroot") {
        &*OAKS
    } else if matches!(species, "dewdant" | "barricant") {
        &*ANTS
    } else if matches!(species, "midgebit" | "skeeterex") {
        &*MOSQUITOES
    } else if matches!(species, "owletch" | "hollowl" | "gloamowl") {
        &*OWLS
    } else if matches!(species, "flurrit" | "hareskift") {
        &*HARES
    } else if matches!(species, "clinklaw" | "trapnack") {
        &*CRAYFISH
    } else if species == "tactunnel" {
        &*TACTUNNEL
    } else if matches!(species, "driftpeg" | "fencicle" | "rimeguard") {
        &*FENCES
    } else if matches!(species, "burrowbill" | "bankwing") {
        &*BANK_SWALLOWS
    } else if matches!(species, "tussnip" | "silksod" | "dakotaskip") {
        &*SKIPPERS
    } else if matches!(species, "vanechick" | "silohawk") {
        &*PRAIRIE_HAWKS
    } else if matches!(species, "rustlebee" | "patchebee" | "rivetqueen") {
        &*BEES
    } else if matches!(species, "clickit" | "windhopper") {
        &*HOPPERS
    } else if matches!(species, "skimnymph" | "rimefoil") {
        &*DRAGONFLIES
    } else if species == "vergloom" {
        &*VERGLOOM
    } else if matches!(species, "loomlet" | "inverveil") {
        &*MIRAGES
    } else if matches!(species, "sparkveil" | "aurorill" | "polarisma") {
        &*AURORAS
    } else if matches!(species, "chislet" | "buttermuse") {
        &*BUTTER
    } else if matches!(species, "hatchit" | "doublehex") {
        &*HAUNTED_TIMBER
    } else if matches!(species, "pipcorn" | "pufflare" | "popummel") {
        &*POPCORN
    } else if matches!(species, "scraplow" | "plowzer") {
        &*SNOWPLOW_BEASTS
    } else if matches!(species, "doughlin" | "crumcone" | "pailbaron") {
        &*COOKIES
    } else if species == "sludgeski" {
        &*SLUDGESKI
    } else if matches!(species, "totlit" | "casserogre") {
        &*HOTDISH
    } else if species == "bitterry" {
        &*BITTERRY
    } else if matches!(species, "pucklet" | "skatuff" | "goalossus") {
        &*HOCKEY_ICE
    } else if matches!(species, "snowpip" | "squallfin" | "whitewhirl") {
        &*BUNTINGS
    } else {
        &*EVOLUTIONS
    };
    let part_offset = m.parts.len();
    for p in asset.parts.iter().filter(|p| p.species == species) {
        let joint = match p.joint.as_str() {
            "body" => BODY,
            "head" => HEAD,
            "jaw" => JAW,
            "brow_left" => LEFT_BROW,
            "brow_right" => RIGHT_BROW,
            "lid_0" => EYES,
            "focus_0" => EYES + 1,
            "edge_0" => EYES + 2,
            "left" => LEFT,
            "right" => RIGHT,
            "tip_left" => LEFT_TIP,
            "tip_right" => RIGHT_TIP,
            "crest" => CREST,
            "crest_right" => RIGHT_CREST,
            "brush" => BRUSH,
            "foot_left" => LEFT_FOOT,
            "foot_right" => RIGHT_FOOT,
            "hind_left" => LEFT_HIND,
            "hind_right" => RIGHT_HIND,
            _ => panic!("unknown native starter attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed starter sculpt");
        assert!(p.indices.iter().all(|&i| (i as usize) < n));
        let first = m.mesh.positions.len();
        let start = m.mesh.indices.len();
        m.mesh.positions.extend(&p.positions);
        m.mesh.normals.extend(
            p.normals
                .iter()
                .map(|n| Vec3::from_array(*n).normalize_or(Vec3::Y).to_array()),
        );
        let authored_part=m.parts.len()-part_offset;
        m.mesh.colors.extend(p.pigments.iter().map(|w| {
            let pigment = if species == "kettlurk" {
                crate::kettlurk_flow::liquid_pigment(&p.name, authored_part, *w)
            } else {
                *w
            };
            let w = Vec3::from_array(pigment).clamp(Vec3::ZERO, Vec3::ONE);
            (w / w.element_sum().max(1.)).extend(1.).to_array()
        }));
        if species == "kettlurk" {
            let uv = if p.name == "curved web finger" {
                let side = p.joint.strip_prefix("tip_").expect("guardian finger side");
                let (arm_index, arm) = asset.parts.iter().enumerate()
                    .find(|(_, part)| part.name == "upper current arm" && part.joint == side)
                    .expect("bearing guardian arm");
                crate::kettlurk_flow::finger_uv(
                    &arm.positions, part_offset + arm_index, &p.positions, &p.pigments,
                )
            } else {
                crate::kettlurk_flow::loft_uv(&p.name, m.parts.len(), &p.pigments)
            };
            m.mesh.uvs.extend(uv);
        } else {
            m.mesh.uvs.extend(std::iter::repeat_n([0.; 2], n));
        }
        m.owners.extend(std::iter::repeat_n(joint, n));
        m.mesh
            .indices
            .extend(p.indices.iter().map(|i| first as u32 + i));
        m.parts.push(crate::species_rig::Anatomy {
            name: format!("{joint}/{}-{}", p.name, m.parts.len()),
            vertices: first..m.mesh.positions.len(),
            indices: start..m.mesh.indices.len(),
            material: 0,
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn borealynx_fire_tufts_join_real_ears_and_continuous_legs_keep_planted_toes() {
        let parts:Vec<_>=EVOLUTIONS.parts.iter().filter(|p|p.species=="borealynx").collect();
        assert_eq!(parts.len(),12);
        let hit=|o:Vec3,[a,b,c]:[Vec3;3]| {
            let d=Vec3::new(1.,0.013,0.021);let e1=b-a;let e2=c-a;let q=d.cross(e2);let det=e1.dot(q);
            if det.abs()<0.00000001{return false}
            let u=(o-a).dot(q)/det;
            if !(0.0..=1.0).contains(&u){return false}
            let r=(o-a).cross(e1);let v=d.dot(r)/det;
            v>=0.&&u+v<=1.&&e2.dot(r)/det>0.0001
        };
        for owner in ["crest","crest_right"] {
            let ear=parts.iter().find(|p|p.name=="mature dark ear"&&p.joint==owner).unwrap();
            let flame=parts.iter().find(|p|p.name=="plumed ember tuft"&&p.joint==owner).unwrap();
            let tris:Vec<_>=ear.indices.chunks_exact(3).map(|i|[i[0],i[1],i[2]].map(|j|Vec3::from_array(ear.positions[j as usize]))).collect();
            let overlap=flame.positions.iter().filter(|p|tris.iter().filter(|&&t|hit(Vec3::from_array(**p),t)).count()%2==1).count();
            assert!(overlap>=28,"actual connected ember/ear vertices {overlap}");
            assert!(flame.positions.iter().any(|p|p[1]>118.9));
        }
        let mut m=Model::new([[255;3],[247,123,49],[140,214,231],[0;3]],crate::regional_mesh::Gaze::for_species("borealynx"));
        assert!(super::super::mammals::sculpt(&mut m,"borealynx"));
        let limbs=m.parts.iter().filter(|p|p.name.contains("/continuous frost-pelt leg-")).collect::<Vec<_>>();
        assert_eq!(limbs.len(),4);
        for (owner,contact) in [(LEFT_FOOT,294),(RIGHT_FOOT,294),(LEFT_HIND,244),(RIGHT_HIND,244)] {
            let surface=limbs.iter().find(|p|m.owners[p.vertices.start]==owner).unwrap();
            assert!(surface.vertices.clone().all(|i|m.owners[i]==owner));
            assert_eq!(surface.indices.len(),6*(surface.vertices.len()-2));
            let pad_top=if matches!(owner,LEFT_HIND|RIGHT_HIND){20.}else{24.};
            let frost=surface.vertices.clone().filter(|&i|m.mesh.positions[i][1]>pad_top && m.mesh.colors[i][2]>0.6).count();
            assert!(frost>20,"visible native cyan fur transition above the real pad");
            assert_eq!(m.mesh.positions.iter().zip(&m.owners).filter(|(p,j)|**j==owner && p[1]<=5.95).count(),contact);
        }
        assert_eq!(m.hinges[CREST],Some(Vec3::new(-15.,73.,40.)));
        assert_eq!(m.hinges[RIGHT_CREST],Some(Vec3::new(15.,73.,40.)));
        assert_eq!(m.hinges[crate::regional_species::JAW],Some(Vec3::new(0.,51.,60.)));
        assert_eq!(m.hinges[BRUSH],Some(Vec3::new(0.,49.,-39.)));
        m.finish();
        assert!(m.mesh.positions.len()<=20_000);
        assert!(m.mesh.positions.iter().all(|p|p.iter().all(|v|v.is_finite())));
    }

    #[test]
    fn cyprielle_crown_and_skirt_are_thin_orchid_petals_and_curled_stems_stay_open() {
        let parts:Vec<_>=EVOLUTIONS.parts.iter().filter(|p|p.species=="cyprielle").collect();
        assert_eq!(parts.len(),7);
        for leaf in parts.iter().filter(|p|matches!(p.name.as_str(),"standard"|"petal"|"lip")) {
            let mut spans=std::collections::HashMap::<(i32,i32),(f32,f32)>::new();
            for p in &leaf.positions {
                let e=spans.entry(((p[0]*1000.).round()as i32,(p[1]*1000.).round()as i32)).or_insert((p[2],p[2]));
                e.0=e.0.min(p[2]);e.1=e.1.max(p[2]);
            }
            let mut depth:Vec<_>=spans.values().map(|&(l,h)|h-l).filter(|d|*d>0.1).collect();
            depth.sort_by(f32::total_cmp);
            assert!(depth.len()>200 && depth[depth.len()/2]<5.0 && *depth.last().unwrap()<11.5);
        }
        let mut m=Model::new([[255;3],[239,107,165],[33,82,65],[0;3]],crate::regional_mesh::Gaze::for_species("cyprielle"));
        assert!(super::super::forest::sculpt(&mut m,"cyprielle"));
        for (side,tip,arm,crest) in [(-1.,LEFT_TIP,LEFT,CREST),(1.,RIGHT_TIP,RIGHT,RIGHT_CREST)] {
            assert_eq!(m.hinges[tip],Some(Vec3::new(side*40.,54.-side*9.,11.)));
            assert_eq!(m.hinges[arm],Some(Vec3::new(side*4.,54.,2.)));
            assert_eq!(m.hinges[crest],Some(Vec3::new(side*7.,78.,-1.)));
            let curl=m.mesh.positions.iter().zip(&m.owners).filter(|(_,j)|**j==tip).map(|(p,_)|p).collect::<Vec<_>>();
            let aperture=curl.iter().map(|p|(p[0].abs()-41.).hypot(p[1]-(64.-9.*side))).fold(f32::INFINITY,f32::min);
            assert!(aperture>7.2, "actual negative-space aperture {aperture}");
            let depth=curl.iter().map(|p|p[2]).fold(f32::NEG_INFINITY,f32::max)
                -curl.iter().map(|p|p[2]).fold(f32::INFINITY,f32::min);
            assert!(depth<10.3, "living folded stem, not a thick round wrist");
        }
        m.finish();
        let tri:Vec<_>=m.mesh.indices.chunks_exact(3).filter(|ids|ids.iter().all(|&i|m.owners[i as usize]<EYES))
            .map(|i|[i[0],i[1],i[2]].map(|j|Vec3::from_array(m.mesh.positions[j as usize]))).collect();
        let d=Vec3::new(-1.,0.25,0.).normalize();
        let mut exposed=0;
        for (i,&p) in m.mesh.positions.iter().enumerate() {
            if m.owners[i]<EYES || Vec3::from_array(m.mesh.normals[i]).dot(d)<=0.1 {continue}
            let o=Vec3::from_array(p)+d*0.00025;
            let blocked=tri.iter().any(|&[a,b,c]| {
                let e1=b-a;let e2=c-a;let q=d.cross(e2);let det=e1.dot(q);
                if det.abs()<0.000000001{return false}
                let u=(o-a).dot(q)/det;
                if !(0.0..=1.0).contains(&u){return false}
                let r=(o-a).cross(e1);let v=d.dot(r)/det;
                v>=0.&&u+v<=1.&&e2.dot(r)/det>0.
            });
            if !blocked {exposed+=1}
        }
        assert!(exposed>=240,"actual face visibility on the shaded side: {exposed}");
    }

    #[test]
    fn slipperina_curl_reveals_native_gaze_and_lateral_petals_are_true_thin_blades() {
        let parts:Vec<_>=EVOLUTIONS.parts.iter().filter(|p|p.species=="slipperina").collect();
        assert_eq!(parts.len(),4);
        let hood=parts.iter().find(|p|p.name=="hood").unwrap();
        assert!(hood.pigments.iter().filter(|w|w[0]>0.72).count()>60);
        for petal in parts.iter().filter(|p|p.name=="petal") {
            assert!(matches!(petal.joint.as_str(),"tip_left"|"tip_right"));
            let mut spans=std::collections::HashMap::<(i32,i32),(f32,f32)>::new();
            for p in &petal.positions {
                let e=spans.entry(((p[0]*1000.).round()as i32,(p[1]*1000.).round()as i32)).or_insert((p[2],p[2]));
                e.0=e.0.min(p[2]);e.1=e.1.max(p[2]);
            }
            let mut depth:Vec<_>=spans.values().map(|&(l,h)|h-l).filter(|d|*d>0.1).collect();
            depth.sort_by(f32::total_cmp);
            assert!(depth.len()>900 && depth[depth.len()/2]<3.6 && *depth.last().unwrap()<8.0);
        }
        let mut m=Model::new([[255; 3],[189,132,222],[33,82,90],[0;3]],crate::regional_mesh::Gaze::for_species("slipperina"));
        assert!(super::super::forest::sculpt(&mut m,"slipperina"));
        assert_eq!(m.hinges[LEFT],Some(Vec3::new(1.,51.,2.)));
        assert_eq!(m.hinges[RIGHT],Some(Vec3::new(1.,51.,2.)));
        assert_eq!(m.hinges[LEFT_TIP],Some(Vec3::new(-18.,62.,6.)));
        assert_eq!(m.hinges[RIGHT_TIP],Some(Vec3::new(18.,54.,6.)));
        m.finish();
        let tri:Vec<_>=m.mesh.indices.chunks_exact(3).filter(|ids|ids.iter().all(|&i|m.owners[i as usize]<EYES))
            .map(|i|[i[0],i[1],i[2]].map(|j|Vec3::from_array(m.mesh.positions[j as usize]))).collect();
        // Test actual authored plus native curved petals and face, not
        // a stand-in visor: visible eye vertices against all non-eye triangles.
        for (deg, threshold) in [(60.0_f32,245),(90.,80)] {
            let a=deg.to_radians();let d=Vec3::new(a.sin(),0.25,a.cos()).normalize();
            let mut exposed=0;
            for (i,&p) in m.mesh.positions.iter().enumerate() {
                if m.owners[i]<EYES || Vec3::from_array(m.mesh.normals[i]).dot(d)<=0.1 {continue}
                let o=Vec3::from_array(p)+d*0.00025;
                let blocked=tri.iter().any(|&[a,b,c]| {
                    let e1=b-a;let e2=c-a;let q=d.cross(e2);let det=e1.dot(q);
                    if det.abs()<0.000000001{return false}
                    let u=(o-a).dot(q)/det;
                    if !(0.0..=1.0).contains(&u){return false}
                    let r=(o-a).cross(e1);let v=d.dot(r)/det;
                    v>=0.&&u+v<=1.&&e2.dot(r)/det>0.
                });
                if !blocked {exposed+=1}
            }
            assert!(exposed>=threshold,"actual visible native eye vertex count at {deg}: {exposed}");
        }
    }

    #[test]
    fn birchit_bark_lenticels_are_real_dual_face_recesses_and_gaze_is_seated() {
        let parts:Vec<_>=ART.parts.iter().filter(|p|p.species=="birchit").collect();
        assert_eq!(parts.len(),5);
        let tail=parts.iter().find(|p|p.name=="birch paddle").unwrap();
        assert_eq!(tail.joint,"brush");
        let sample=|t:f32, side:f32| {
            let x=31.+17.*t-2.*(std::f32::consts::PI*t).sin();
            let y=12.+63.*t;
            let mut z=f32::NEG_INFINITY;
            for idx in tail.indices.chunks_exact(3) {
                let [a,b,c]=[idx[0],idx[1],idx[2]].map(|i|tail.positions[i as usize]);
                let d=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]);
                if d.abs()<0.000001 {continue}
                let u=((b[1]-c[1])*(x-c[0])+(c[0]-b[0])*(y-c[1]))/d;
                let v=((c[1]-a[1])*(x-c[0])+(a[0]-c[0])*(y-c[1]))/d;
                if u.min(v).min(1.-u-v)>=-0.000001 {z=z.max(side*(u*a[2]+v*b[2]+(1.-u-v)*c[2]));}
            }
            z
        };
        for side in [-1.,1.] {
            for t in [0.33,0.68] {
                let depression=(sample(t-0.047,side)+sample(t+0.047,side))/2.-sample(t,side);
                assert!(depression>0.35, "both real outer bark grooves {side} {t}: {depression}");
            }
        }
        assert!(tail.pigments.iter().filter(|w|w[0]>0.8).count()>1300);
        assert!(tail.pigments.iter().filter(|w|w[2]>0.8).count()>500);
        let mut m=Model::new([[255;3],[230,165,74],[82,49,24],[0;3]],crate::regional_mesh::Gaze::for_species("birchit"));
        assert!(super::super::mammals::sculpt(&mut m,"birchit"));
        assert_eq!(m.eyes[0].radius,7.);
        assert_eq!(m.hinges[BRUSH],Some(Vec3::new(0.,19.,-11.)));
        let z=m.mesh.positions.iter().zip(&m.owners).filter(|(_,j)|**j>=EYES)
            .map(|(p,_)|p[2]).fold(f32::NEG_INFINITY,f32::max);
        assert!(z<40.5, "native orbital projection {z}");
    }

    #[test]
    fn pouchid_clasping_leaf_is_thin_dark_veined_and_hood_bears_gold_arc() {
        let parts: Vec<_> = ART.parts.iter().filter(|p|p.species=="pouchid").collect();
        assert_eq!(parts.len(),3);
        for leaf in parts.iter().filter(|p|p.name=="bract") {
            let mut spans=std::collections::HashMap::<(i32,i32),(f32,f32)>::new();
            for p in &leaf.positions {
                let key=((p[0]*1000.).round() as i32,(p[1]*1000.).round() as i32);
                let entry=spans.entry(key).or_insert((p[2],p[2]));
                entry.0=entry.0.min(p[2]);entry.1=entry.1.max(p[2]);
            }
            let mut thickness: Vec<_>=spans.values().map(|&(lo,hi)|hi-lo).filter(|t|*t>0.1).collect();
            thickness.sort_by(f32::total_cmp);
            assert!(thickness.len()>900);
            assert!(thickness[thickness.len()/2]<4.2 && thickness.last().unwrap()<&10.0);
            assert!(leaf.pigments.iter().filter(|w| w[2]<0.65 && w[1]<0.07).count()>110);
            assert!(leaf.pigments.iter().all(|w|w[2]>w[1]));
        }
        let hood=parts.iter().find(|p|p.name=="hood").unwrap();
        assert!(hood.pigments.iter().filter(|w|w[1]>0.65).count()>100);
        assert!(hood.pigments.iter().filter(|w|w[0]>0.85).count()>2300);
        let mut m=Model::new([[255;3],[255,213,66],[49,139,49],[0;3]],crate::regional_mesh::Gaze::for_species("pouchid"));
        super::super::pouchid::sculpt(&mut m);
        assert_eq!(m.hinges[LEFT],Some(Vec3::new(-12.,22.,22.)));
        assert_eq!(m.hinges[RIGHT],Some(Vec3::new(12.,22.,22.)));
        assert_eq!(m.hinges[CREST],Some(Vec3::new(-8.,78.,-9.)));
        assert_eq!(m.hinges[RIGHT_CREST],Some(Vec3::new(8.,78.,-9.)));
        assert_eq!(m.parts.iter().filter(|p|p.name.contains("/calyx-")).count(),2);
    }

    #[test]
    fn tactunnel_organic_spade_connection_and_original_forked_coat() {
        let parts=&TACTUNNEL.parts;
        let coat=parts.iter().find(|p|p.name=="arched velvet coat with branching golden contour marks").unwrap();
        for side in [-1.,1.] {
            assert!(coat.positions.iter().zip(&coat.pigments).filter(|(p,w)|p[0]*side>0. && p[2] < -25. && w[1]>0.6).count()>30);
        }
        assert!(coat.pigments.iter().filter(|w|w[1]>0.8).count()>100);
        let hit=|o:Vec3,[a,b,c]:[Vec3;3]| {
            let d=Vec3::new(1.,0.013,0.021);
            let e1=b-a;let e2=c-a;let q=d.cross(e2);let det=e1.dot(q);
            if det.abs()<0.00000001 {return false}
            let u=(o-a).dot(q)/det;
            if !(0.0..=1.0).contains(&u) {return false}
            let r=(o-a).cross(e1);let v=d.dot(r)/det;
            v>=0. && u+v<=1. && e2.dot(r)/det>0.0001
        };
        for owner in ["foot_left","foot_right"] {
            let palm=parts.iter().find(|p|p.name=="broad shovel paw palm"&&p.joint==owner).unwrap();
            let shoulder=parts.iter().find(|p|p.name=="powerful digging shoulder"&&p.joint==owner).unwrap();
            let tri:Vec<_>=palm.indices.chunks_exact(3).map(|i|[i[0],i[1],i[2]].map(|j|Vec3::from_array(palm.positions[j as usize]))).collect();
            let contained=shoulder.positions.iter().filter(|p|tri.iter().filter(|&&t|hit(Vec3::from_array(**p),t)).count()%2==1).count();
            assert!(contained>=165, "actual connected digging paw {owner}: {contained}");
        }
        let mut m=Model::new([[255;3],[255,172,24],[115,65,205],[0;3]],crate::regional_mesh::Gaze::for_species("tactunnel"));
        assert!(super::super::mammals::sculpt(&mut m,"tactunnel"));
        assert_eq!(m.eyes[0].radius,6.);
        assert_eq!(m.hinges[LEFT_BROW],Some(Vec3::new(-16.,55.,54.)));
        assert_eq!(m.hinges[RIGHT_BROW],Some(Vec3::new(16.,55.,54.)));
    }

    #[test]
    fn clickit_has_dark_flat_elytra_angular_spring_thighs_and_lime_feeler_tips() {
        let parts: Vec<_> = HOPPERS.parts.iter().filter(|p| p.species == "clickit").collect();
        assert_eq!(parts.len(), 37);
        for arm in ["left", "right"] {
            let shell = parts.iter().find(|p| p.joint==arm && p.name=="folded leaf-textured dorsal forewing").unwrap();
            let height = shell.positions.iter().map(|p| p[1]).fold(f32::NEG_INFINITY,f32::max)
                - shell.positions.iter().map(|p|p[1]).fold(f32::INFINITY,f32::min);
            assert!(height < 17. && shell.pigments.iter().filter(|w|w[2]>0.7).count() > 350);
            assert!(shell.pigments.iter().filter(|w|w[1]>0.7).count()>300);
        }
        for hind in ["hind_left", "hind_right"] {
            let thigh = parts.iter().find(|p|p.joint==hind && p.name=="spring loaded muscular femur").unwrap();
            let height=thigh.positions.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max)
                - thigh.positions.iter().map(|p|p[1]).fold(f32::INFINITY,f32::min);
            assert!(height > 30.);
            assert!(thigh.pigments.iter().filter(|w|w[1]>0.7).count()<250);
        }
        for owner in ["crest", "crest_right"] {
            let antenna=parts.iter().find(|p|p.joint==owner && p.name=="swept articulated tactile antenna").unwrap();
            assert!(antenna.pigments.last().unwrap()[1] > 0.9 && antenna.pigments[0][2] > 0.9);
        }
        let abdomen=parts.iter().find(|p|p.name=="five-ring tapered abdominal bellows").unwrap();
        assert!(abdomen.pigments.iter().filter(|p|p[2] > 0.7).count() > 600);
    }

    #[test]
    fn tapduck_has_swept_overlapping_primaries_and_real_raised_tail() {
        let parts: Vec<_> = TAG_DUCKS.parts.iter().filter(|p| p.species == "tapduck").collect();
        assert_eq!(parts.len(), 27);
        for owner in ["tip_left", "tip_right"] {
            let blades: Vec<_> = parts.iter().filter(|p| p.joint == owner && p.name == "independent tag wing primary feather").collect();
            assert_eq!(blades.len(), 3);
            for blade in blades {
                let start = blade.positions[0];
                let end = blade.positions.last().unwrap();
                assert!((start[2]-13.).abs() < 0.001 && end[2] < 0.);
                assert!(end[0].abs() > 40. && (start[0].abs()-26.).abs() < 0.01);
            }
        }
        let tail: Vec<_> = parts.iter().filter(|p| p.name == "overlapping swept tail fan feather").collect();
        assert_eq!(tail.len(), 4);
        for feather in tail {
            assert_eq!(feather.joint, "body");
            assert_eq!(feather.positions[0][2], -10.);
            let end = feather.positions.last().unwrap();
            assert!(end[1] >= 59. && end[2] <= -38.5);
        }
        let bib = parts.iter().find(|p| p.name == "tapered living neck and collar bib").unwrap();
        assert!(bib.pigments.iter().filter(|p| p[0] > 0.6).count() > 100);
    }

    #[test]
    fn zapsap_has_original_broad_spoon_leaves_and_pale_root() {
        let selected: Vec<_> = BEETS.parts.iter().filter(|p| p.species == "zapsap").collect();
        assert_eq!(selected.len(), 20);
        let leaves: Vec<_> = selected.iter().filter(|p| p.name.starts_with("ribbed scalloped beet leaf")).collect();
        assert_eq!(leaves.len(), 2);
        for leaf in leaves {
            assert!(matches!(leaf.joint.as_str(), "crest" | "crest_right"));
            let middle: Vec<_> = leaf.positions.iter().filter(|p| (27.0..34.0).contains(&p[0].abs())).collect();
            let range = |axis: usize| middle.iter().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max)
                - middle.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min);
            assert!(range(1) > 27.0 && range(2) < 9.5, "broad, genuinely flattened spoon blade");
            assert!(leaf.pigments.iter().filter(|w| w[2] > 0.65).count() > 650);
            assert!(leaf.pigments.iter().any(|w| w[2] < 0.65 && w[1] < 0.11), "dark midvein and boundary, not yellow stripe");
        }
        let hull = selected.iter().find(|p| p.name == "ribbed sugar-storing taproot hull").unwrap();
        assert!(hull.pigments.iter().filter(|w| w[1] > 0.80 && w[2] < 0.01).count() > hull.pigments.len() / 2);
        for eye in selected.iter().filter(|p| p.name.starts_with("seed eye white")) {
            let h = eye.positions.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max)
                - eye.positions.iter().map(|p|p[1]).fold(f32::INFINITY,f32::min);
            assert!(h > 14.0, "tall native white orbital window");
        }
    }

    use super::*;
    use crate::regional_mesh::Gaze;
    #[test]
    fn kettlurk_uv_advection_follows_actual_loft_and_white_foam_without_changing_geometry() {
        let mut m=Model::new([[255;3],[98,205,238],[57,57,164],[0;3]],Gaze::for_species("kettlurk"));
        append(&mut m,"kettlurk");
        assert_eq!(m.mesh.positions.len(),16484);
        assert_eq!(m.mesh.uvs.len(),m.mesh.positions.len());
        let mut first=0;
        for (i,part) in KETTLURK.parts.iter().enumerate() {
            let n=part.positions.len();
            let uv=&m.mesh.uvs[first..first+n];
            assert_eq!(&m.mesh.positions[first..first+n],part.positions.as_slice(),"source geometry is immutable");
            if part.name == "curved web finger" {
                let side = part.joint.strip_prefix("tip_").unwrap();
                let (arm_index, arm) = KETTLURK.parts.iter().enumerate()
                    .find(|(_, p)| p.name == "upper current arm" && p.joint == side).unwrap();
                let (near, _) = crate::kettlurk_flow::nearest_loft_ring(&arm.positions, 20, part.positions[0]);
                let arm_uv = crate::kettlurk_flow::loft_uv(&arm.name, arm_index, &arm.pigments);
                assert_eq!(uv[0][0], arm_uv[near][0], "finger starts at bearing current phase");
                let span = uv[n - 1][0] - uv[0][0];
                // The wave now bends into a much longer actual side current.
                // Compare the longitudinal UV span to the original finger
                // arc length relative to the new parent, not the obsolete
                // shortcut's pre-bend interval.
                let length=|points:&[[f32;3]],sides:usize| {
                    let mut centers=vec![Vec3::from_array(points[0])];
                    for ring in points[1..points.len()-1].chunks_exact(sides) {
                        centers.push(ring.iter().map(|&v|Vec3::from_array(v)).sum::<Vec3>()/sides as f32);
                    }
                    centers.push(Vec3::from_array(points[points.len()-1]));
                    centers.windows(2).map(|p|p[0].distance(p[1])).sum::<f32>()
                };
                let expected=1.75*length(&part.positions,16)/length(&arm.positions,20);
                assert!((span-expected).abs()<0.0001 && (0.29..0.55).contains(&span),
                    "branch current spans its actual curved bearing arc: {span}, expected {expected}");
                assert!(uv.windows(2).all(|p| p[1][0] >= p[0][0]));
            } else {
                assert_eq!(uv,crate::kettlurk_flow::loft_uv(&part.name,i,&part.pigments).as_slice());
            }
            if part.name=="interwoven current" {
                assert!(uv[n-1][0]-uv[0][0]>1.7);
                assert!(uv.windows(2).all(|p|p[1][0]>=p[0][0]));
                // The same column of every actual ring must now keep its
                // crosswise coordinate regardless of moving pigment. This
                // prevents a transverse metallic band instead of streaming.
                assert!(uv.iter().all(|t|(0.14..=0.58).contains(&t[1])));
                let rings=&uv[1..n-1];
                let first_ring=&rings[..20];
                assert!(rings.chunks_exact(20).all(|r|r.iter().zip(first_ring).all(|(a,b)|a[1]==b[1])));
                assert!(first_ring.iter().map(|v|v[1]).fold(0.,f32::max)-first_ring.iter().map(|v|v[1]).fold(1.,f32::min)>0.43);
                assert!((first_ring[0][1]-first_ring[19][1]).abs()<0.012);
                assert!(part.pigments.iter().zip(&m.mesh.colors[first..first+n]).all(|(src, dst)|
                    dst[1]+1e-6>=src[1] && dst[0]<=src[0]+1e-6 && dst[2]<=src[2]+1e-6));
                let live=&m.mesh.colors[first..first+n];
                let white=live.iter().filter(|w|w[0]>w[1].max(w[2])).count()*100/n;
                let cyan=live.iter().filter(|w|w[1]>w[0].max(w[2])).count()*100/n;
                // The new true descending sheet has clear cyan volume,
                // not the old pair of contrasting dark perimeter
                // stripes. Whitewater belongs to the actual foam seams.
                assert!(white<=3,"body does not turn opaque white");
                assert!((91..=100).contains(&cyan),"cyan carries the continuous wave surface");
                let indigo=live.iter().filter(|w|w[2]>w[0].max(w[1])).count()*100/n;
                assert!((1..=6).contains(&indigo),"only the high crest pocket retains dense indigo");
                assert!(part.pigments.iter().any(|p|p[2]>0.8),"deep native trough pigment remains even as flow UV no longer follows color");
            }
            if matches!(part.name.as_str(),"surface foam eddy ribbon"|"arm whitewater seam"|"palm whitewater seam") {
                assert!(uv.iter().all(|t|t[1]>0.65), "actual crest remains continuous white foam");
            }
            if matches!(part.name.as_str(),"tiny pointed spectral gaze"|"swept horn"|"sharp angled brow blade") {
                for (src,dst) in part.pigments.iter().zip(&m.mesh.colors[first..first+n]) {
                    for k in 0..3 { assert!((src[k]-dst[k]).abs()<1e-5,"protected authored eye/horn ink"); }
                }
            }
            if part.name=="tiny pointed spectral gaze" { assert!(uv.iter().all(|t|*t==[0.,crate::kettlurk_flow::GAZE_V])); }
            if matches!(part.name.as_str(),"narrow angular spectral eye socket"|"swept horn"|"forked crown crest"|"sharp angled brow blade") { assert!(uv.iter().all(|t|*t==[0.,0.015])); }
            if part.name=="angular water mask" {
                for (i,coordinate) in uv.iter().enumerate() {
                    let t=crate::kettlurk_flow::loft_ring_t(i,n,20);
                    if t>=0.50 {assert_eq!(*coordinate,[0.,0.015]);}
                    else {assert!((0.14..=0.58).contains(&coordinate[1]));}
                }
                for (src,dst) in part.pigments.iter().zip(&m.mesh.colors[first..first+n]) {
                    let expected=[src[0]*0.90,src[1]+src[0]*0.10+src[2]*0.30,src[2]*0.70];
                    for k in 0..3 {assert!((expected[k]-dst[k]).abs()<1e-5,"original protected horned face pigment unchanged");}
                }
            }
            if part.name=="raised blade of spiral foam" {
                let live=&m.mesh.colors[first..first+n];
                let white=live.iter().filter(|w|w[0]>w[1].max(w[2])).count()*100/n;
                let dark=live.iter().filter(|w|w[2]>w[0].max(w[1])).count()*100/n;
                if i==6 {assert!((63..=69).contains(&white),"the plunging whitecap retains a clear cyan underside, separate from the dark swept horns");}
                if i==7 {
                    let cyan=live.iter().filter(|w|w[1]>w[0].max(w[2])).count()*100/n;
                    assert!(cyan>=97 && white<=2 && dark<=2,"the lower sheet cannot paint a false dark ring");
                    assert!(part.pigments[0][0]>0.65 && part.pigments[n-1][0]<0.15,
                        "white aeration is localized at the actual grounded wash");
                }
            }
            if part.name=="raised blade of spiral foam" && i==7 {
                assert!(uv[0][0]-uv[n-1][0]>1.7);
                assert!(uv.windows(2).all(|p|p[0][0]>=p[1][0]),"new upward-authored apron must flow downhill");
            }
            first+=n;
        }
        assert_eq!(first,m.mesh.positions.len());
        let mut other=Model::new([[255;3],[98,205,238],[57,57,164],[0;3]],Gaze::for_species("barbelisk"));
        append(&mut other,"barbelisk");
        assert!(other.mesh.uvs.iter().all(|t|*t==[0.;2]),"no surface changes to any other species");
    }

    #[test]
    fn kettlurk_native_white_current_ribbons_and_indigo_troughs_survive_palette_binding() {
        let parts=&KETTLURK.parts;
        assert_eq!(parts.len(),47);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),16484);
        assert_eq!(parts.iter().map(|p|p.indices.len()/3).sum::<usize>(),32780);
        for p in parts.iter().filter(|p| matches!(p.name.as_str(),"interwoven current"|"upper current arm"|"webbed palm"|"swept horn")) {
            let total=p.pigments.len();
            let ink=|w:&[f32;3]|(1.-w[0]-w[1]-w[2]).max(0.);
            let dominant=|j:usize|p.pigments.iter().filter(|w|w[j]>(0..3).filter(|&k|k!=j).map(|k|w[k]).fold(ink(w),f32::max)).count()*100/total;
            // Source has bright interrupted crests, deeper troughs and a true
            // black edge; the articulated distal water blades carry greater white coverage.
            if p.name=="interwoven current" {
                assert!((2..=10).contains(&dominant(0)),"localized pale surface glints");
                assert!(dominant(1)>=79,"the broad falling sheets are clear cyan");
                assert!((4..=14).contains(&dominant(2)),"the high trough retains depth");
                assert!(p.pigments.iter().any(|w|w[2]>0.8),"deep crest pocket");
                // A thick dark perimeter read as a closed ring even
                // where actual geometry had no opening.
                assert!(p.pigments.iter().filter(|w|ink(w)>w[0].max(w[1]).max(w[2])).count()*100/total<=3);
                continue;
            }
            let white_range=match p.name.as_str() {"webbed palm"=>46..=53,"swept horn"=>23..=28,"interwoven current"=>38..=42,_=>32..=37};
            assert!(white_range.contains(&dominant(0)),"{} white crest coverage",p.name);
            let cyan_range=if p.name=="webbed palm" {8..=15} else if p.name=="swept horn" {30..=35} else {23..=34};
            assert!(cyan_range.contains(&dominant(1)),"{} cyan coverage",p.name);
            let dark_range=if p.name=="swept horn" {20..=25} else if p.name=="interwoven current" {12..=16} else {18..=22};
            assert!(dark_range.contains(&dominant(2)),"{} indigo trough coverage",p.name);
            assert!(p.pigments.iter().filter(|w|ink(w)>w[0].max(w[1]).max(w[2])).count()*100/total>=if p.name=="swept horn" {18} else {14},"{} ink edge coverage",p.name);
        }
        assert_eq!(parts.iter().filter(|p|p.name=="raised blade of spiral foam").count(),2);
        // The guardian is a living breaker, not a helmet and armored
        // humanoid. Real crown surf spans from shoulder to outer curl,
        // filling volume above its characteristic open centre; both
        // broad spilling tongues reach the supporting shallow pool.
        let upper=parts.iter().filter(|p|p.name=="raised blade of spiral foam")
            .max_by(|a,b|a.positions.iter().map(|p|p[1]).fold(0.,f32::max)
                .total_cmp(&b.positions.iter().map(|p|p[1]).fold(0.,f32::max))).unwrap();
        let span=|p:&Part, axis:usize|p.positions.iter().map(|p|p[axis]).fold(f32::NEG_INFINITY,f32::max)
            -p.positions.iter().map(|p|p[axis]).fold(f32::INFINITY,f32::min);
        assert!(span(upper,0)>82. && (30. ..35.).contains(&span(upper,1)),"high broken lip, not a descending outer ring");
        assert!(upper.positions.iter().any(|p|p[1]>102.));
        assert!(upper.pigments.iter().filter(|p|p[0]>0.8).count()*100/upper.pigments.len()>=27);
        for name in ["jagged base spray blade 3","jagged base spray blade 4"] {
            let sheet=parts.iter().find(|p|p.name==name).unwrap();
            assert!(span(sheet,0)>30. && span(sheet,1)>30. && span(sheet,2)>20.);
            assert!(sheet.positions.iter().any(|p|p[1]<2.5));
        }
        let mask=parts.iter().find(|p|p.name=="angular water mask").unwrap();
        assert!((64. ..66.).contains(&span(mask,0)) && (59. ..62.).contains(&span(mask,2)),"the horned wave lip continues directly into the breaker");
        let crest_contact=upper.positions.iter().flat_map(|a|mask.positions.iter()
            .map(move |b|Vec3::from_array(*a).distance_squared(Vec3::from_array(*b))))
            .fold(f32::INFINITY,f32::min);
        assert!(crest_contact<1., "sculpted wave crest must meet the face, not become a detached cap");
        assert!(parts.iter().filter(|p|p.name=="raised blade of spiral foam")
            .flat_map(|p|&p.positions).all(|p|p[1]>=0.),"whitewater remains above the ground");

        assert_eq!(parts.iter().filter(|p|p.name=="forked crown crest").count(),2);
        assert_eq!(parts.iter().filter(|p|p.name.starts_with("jagged base spray blade")).count(),5);
        assert_eq!(parts.iter().filter(|p|p.name=="surface foam eddy ribbon"&&p.joint=="body").count(),4);
        for sheet in parts.iter().filter(|p|p.name=="surface foam eddy ribbon") {
            assert!(sheet.pigments.iter().all(|p|p[0]>0.76),"actual white crest surface");
            assert!(parts.iter().filter(|p|p.name=="interwoven current").any(|p|
                sheet.positions.iter().any(|a|p.positions.iter().any(|b|
                    Vec3::from_array(*a).distance_squared(Vec3::from_array(*b))<0.25))),
                "raised foam turbulence must remain attached to the underlying current");
        }
        // Both exposed faces of the complete continuous cascade arm carry
        // a full-length physically attached shallow whitewater seam, not
        // separate caps or a floating palm plate.
        for (name, joint, parent) in [
            ("arm whitewater seam","left","upper current arm"),
            ("arm whitewater seam","right","upper current arm"),
        ] {
            let seams: Vec<_> = parts.iter().filter(|p|p.name==name&&p.joint==joint).collect();
            let surface=parts.iter().find(|p|p.name==parent&&p.joint==joint).unwrap();
            assert_eq!(seams.len(),2);
            for seam in seams {
                assert!(seam.pigments.iter().all(|p|p[0]>0.81));
                let nearest=seam.positions.iter().flat_map(|a|surface.positions.iter()
                    .map(move |b|Vec3::from_array(*a).distance_squared(Vec3::from_array(*b))))
                    .fold(f32::INFINITY,f32::min);
                assert!(nearest < 0.5, "foam must physically follow its native sheet");
            }
        }
        assert!(parts.iter().all(|p|p.name!="webbed palm" && p.name!="palm whitewater seam"));
        for arm in parts.iter().filter(|p|p.name=="upper current arm") {
            assert_eq!(arm.positions.len(),1062);
            assert!(span(arm,1)>56.0,"single skin must run from shoulder through the webbed palm");
        }
        for pool in parts.iter().filter(|p|p.name=="braced water foot") {
            assert!(span(pool,0)>55. && span(pool,2)>30. && span(pool,1)<8.,
                "grounded support must look like a wide shallow tidal pool, not a shoe");
            assert!(pool.positions.iter().any(|p|p[1]==0.));
            assert!(pool.normals.iter().all(|n| (Vec3::from_array(*n).length()-1.).abs()<0.002),
                "no collapsed floor clamp or zero normals on the planted liquid base");

        }
        assert_eq!(parts.iter().filter(|p|p.name=="tiny pointed spectral gaze"&&p.joint=="focus_0").count(),2);
        assert!(parts.iter().flat_map(|p|&p.pigments).all(|w|w.iter().all(|v|(0.0..=1.0).contains(v))&&w.iter().sum::<f32>()<=1.00001));
    }

    #[test]
    fn kettlurk_foam_and_spectral_gaze_survive_opposed_source_occlusion() {
        // A genuine source-geometry occlusion check, not a render claim.
        // The 286b native capture had an almost invisible drooping gaze,
        // even though the slots existed. Trace the exact authored triangles
        // from six opposed/oblique directions and count only frontmost
        // gaze/foam triangles. Do not count hidden geometry or a painted iris.
        const S: usize = 192;
        let mut total_eye = 0;
        let mut total_foam = 0;
        for angle in [-1.57_f32, -1., -0.54, 0.57, 1.14, 2.14] {
            let (sn, cs) = angle.sin_cos();
            let mut depth = vec![f32::NEG_INFINITY; S*S];
            let mut owner = vec![usize::MAX; S*S];
            for (part, p) in KETTLURK.parts.iter().enumerate() {
                let points = p.positions.iter().map(|v| {
                    let [x,y,z] = *v;
                    let u = cs*x + sn*z;
                    let d = cs*z - sn*x;
                    [96.+u*0.82,169.-y+d*0.12,d+y*0.18]
                }).collect::<Vec<_>>();
                for tri in p.indices.chunks_exact(3) {
                    let [a,b,c] = [tri[0],tri[1],tri[2]].map(|i|points[i as usize]);
                    let den = (b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]);
                    if den.abs()<1e-8 { continue; }
                    let bounds = |k:usize| {
                        let lo = a[k].min(b[k]).min(c[k]).ceil() as i32;
                        let hi = a[k].max(b[k]).max(c[k]).floor() as i32;
                        lo.max(0)..=hi.min((S-1) as i32)
                    };
                    for x in bounds(0) {
                        for y in bounds(1) {
                            let x0=x as f32-c[0];let y0=y as f32-c[1];
                            let l=((b[1]-c[1])*x0+(c[0]-b[0])*y0)/den;
                            let m=((c[1]-a[1])*x0+(a[0]-c[0])*y0)/den;
                            let h=1.-l-m;
                            if l.min(m).min(h)<0. { continue; }
                            let z=l*a[2]+m*b[2]+h*c[2];
                            let i=y as usize*S+x as usize;
                            if z>depth[i] { depth[i]=z; owner[i]=part; }
                        }
                    }
                }
            }
            let count = |part|owner.iter().filter(|&&v|v==part).count();
            let eyes=count(11)+count(14);
            let foam=count(1)+count(2)+count(4)+count(5);
            assert!(eyes>=10, "the spectral slits are occluded at {angle}: {eyes} pixels");
            assert!(foam>=95, "the broad aerated currents disappeared at {angle}: {foam} pixels");
            assert!(count(6)>=180, "the high breaking lip is occluded at {angle}");
            assert!(count(16)>100 && count(28)>200, "both of the actual swept horns remain readable at {angle}");
            total_eye+=eyes;total_foam+=foam;
        }
        assert!(total_eye>=185 && total_foam>=1200,
            "the visible actual gaze and foam area must improve over the obscured 286b geometry");
    }

    #[test]
    fn kettlurk_horizontal_trough_recedes_below_the_horned_crest() {
        // Compare the real core profiles along the native gaze/travel axis.
        // The inflated 009795 body extended ~42 units forward at mid-height,
        // reading like a solid abdominal sack. A real crescent wave has a
        // recessed centre and a broad outgoing forward wash below it.
        let profile=|lo:f32,hi:f32| {
            KETTLURK.parts.iter().enumerate().filter(|(i,_)|matches!(*i,0|3|7))
                .flat_map(|(_,p)|p.positions.iter())
                .filter(|v|(lo..=hi).contains(&v[1]))
                .map(|v|-0.852*v[0]+0.524*v[2])
                .fold((f32::INFINITY,f32::NEG_INFINITY),|(l,h),v|(l.min(v),h.max(v)))
        };
        let (rear,middle)=profile(38.,52.);
        let (_,wash)=profile(3.,12.);
        let (_,crown)=profile(84.,95.);
        assert!(rear < -60. && middle < 15.,"a long actual trailing trough, not a closed oval abdomen");
        assert!(wash-middle>30. && crown-middle>18.,"the creature's upper and lower water overhang the open front");
        // Shared rig axes, untouched near-ground envelope and actual
        // source horn/optic joins are covered by the other strict tests.
    }

    #[test]
    fn kettlurk_breaker_descends_into_base_and_has_readable_spectral_gaze() {
        let streams=KETTLURK.parts.iter().filter(|p|p.name=="interwoven current").collect::<Vec<_>>();
        assert_eq!(streams.len(),2);
        // Former ring-like streams ended high off the base and curled back
        // upward. The main breaker now pours to the ground; the inner wall
        // returns to the same apron with no second horizontal loop.
        for p in streams {
            let first=p.positions[0];
            let end=*p.positions.last().unwrap();
            assert!(first[1]-end[1]>60. && end[1]<=16.);
            let last_half=&p.positions[p.positions.len()/2..];
            assert!(last_half.iter().map(|v|v[1]).fold(f32::NEG_INFINITY,f32::max)<70.);
        }
        let eyes=KETTLURK.parts.iter().filter(|p|p.name=="tiny pointed spectral gaze").collect::<Vec<_>>();
        assert_eq!(eyes.len(),2);
        for p in eyes {
            assert!(Vec3::from_array(p.positions[0]).distance(Vec3::from_array(*p.positions.last().unwrap()))>8.5);
            assert!(p.pigments.iter().all(|w|w[0]>0.9));
        }
    }

    #[test]
    fn kettlurk_has_rooted_breaker_sheets_and_thin_articulated_curtains() {
        // Keep the broad, rooted breaker established after the lanky
        // native 2fc failure. The a1f84ff7 actual reciprocal capture then
        // exposed excess midspan mass; a separate baseline-bound contract
        // below measures the deliberate thinner normal, not arbitrary
        // retuning of the old thick cross-section ratio.
        let streams:Vec<_>=KETTLURK.parts.iter().filter(|p|p.name=="interwoven current").collect();
        assert_eq!(streams.len(),2);
        let ratio=|p:&Part, ring:usize| {
            let d=(0..10).map(|j|{
                let i=1+20*ring+j;
                Vec3::from_array(p.positions[i]).distance(Vec3::from_array(p.positions[i+10]))
            });
            d.clone().fold(f32::INFINITY,f32::min)/d.fold(0.,f32::max)
        };
        let span=|p:&Part,axis:usize|p.positions.iter().map(|v|v[axis]).fold(f32::NEG_INFINITY,f32::max)
            -p.positions.iter().map(|v|v[axis]).fold(f32::INFINITY,f32::min);
        assert!(span(streams[0],0)>90. && span(streams[0],1)>105. && span(streams[0],2)>65.);
        assert!(span(streams[0],2)>1.5*span(streams[1],2), "one dominant breaker and a thinner overlapping front sheet");
        assert!(streams.iter().all(|p|p.positions.iter().any(|v|v[1]<1.)));
        for r in [11,17,23,29] {
            // The absolute thin inner and articulated-arm constraints
            // still apply; the baseline-bound contract separately proves
            // that both current faces retained their broad authored axes.
            let thickness=|p:&Part|(0..10).map(|j| {
                let i=1+20*r+j;
                Vec3::from_array(p.positions[i]).distance(Vec3::from_array(p.positions[i+10]))
            }).fold(f32::INFINITY,f32::min);
            assert!(thickness(streams[1])<26. && thickness(streams[1])<0.85*thickness(streams[0]),
                "the narrower forward current is substantially thinner than the main sheet");
            for arm in KETTLURK.parts.iter().filter(|p|p.name=="upper current arm") {
                assert!(ratio(arm,r)<0.17);
            }
        }
    }

    #[test]
    fn kettlurk_refined_water_normal_is_thinner_against_immutable_authored_baseline() {
        // Frozen independent opposing-ring measurements of a1f84ff7
        // compact runtime JSON, SHA256
        // 561d773e6e456e613097a9c587900212437eaa580becb1960d1e919f6b012cc9.
        // Design target: 25-35% less normal depth at exposed midspan,
        // rooted ends and vertical flow/crest exact. Allow 5 percentage
        // points around target for the curved physical cross-section;
        // inner bearing r17 retains extra depth for the actual left arm.
        let parts=&KETTLURK.parts;
        assert_eq!(parts.len(),47);
        let diam=|p:&Part,r:usize|{
            let d=(0..10).map(|j|{
                let i=1+20*r+j;
                Vec3::from_array(p.positions[i]).distance(Vec3::from_array(p.positions[i+10]))
            });
            (d.clone().fold(f32::INFINITY,f32::min),d.fold(0.,f32::max))
        };
        let primary=[(5,25.875154,51.080505),(9,29.793565,62.517421),
            (11,30.778426,66.093015),(14,30.866774,63.474312),
            (17,29.301148,60.892655),(20,28.236305,63.067690),
            (23,29.711651,72.863450),(26,33.207221,85.963833),
            (29,34.755995,87.851110),(35,14.409718,35.777668)];
        let inner=[(5,27.611358,48.657676),(9,27.692558,53.197871),
            (11,25.098814,49.085210),(14,20.027080,43.164614),
            (17,16.398900,46.829430),(20,15.302984,59.352335),
            (23,16.236160,75.145743),(26,18.198145,86.130749),
            (29,18.667888,83.136280),(35,6.994720,33.943548)];
        for (i,baseline) in [(0,primary),(3,inner)] {
            assert_eq!(parts[i].name,"interwoven current");
            for (r,old_minor,old_major) in baseline {
                let (minor,major)=diam(&parts[i],r);
                let ratio=minor/old_minor;
                assert!((0.95..=1.02).contains(&(major/old_major)),
                    "sheet breadth lost: part {i} ring {r}");
                let target=match (i,r) {
                    (_,5|35)=>0.9999..=1.0001,
                    (0,17|20)|(3,20)=>0.65..=0.80,
                    (3,17)=>0.72..=0.90, // measured physical arm bearing
                    (_,14|23)=>0.70..=0.92,
                    (_,9|11|26|29)=>0.85..=1.001,
                    _=>unreachable!(),
                };
                assert!(target.contains(&ratio),"normal thickness ratio part {i} ring {r}: {ratio}");
            }
        }
        // The lip compresses in its horizontal normal component; the
        // major opposing diameter here is horizontal, the minor vertical.
        assert_eq!(parts[6].name,"raised blade of spiral foam");
        let (lip_y,lip_x)=diam(&parts[6],17);
        assert!((lip_y-10.248361).abs()<0.001);
        assert!((0.65..=0.85).contains(&(lip_x/16.837784)));
        // Compact FNV-1a float-bit fingerprints of immutable baseline
        // geometry. These compare exact geometry rather than only extents.
        let hash=|values:&[f32]|values.iter().flat_map(|v|v.to_bits().to_le_bytes())
            .fold(14695981039346656037u64,|h,b|(h^u64::from(b)).wrapping_mul(1099511628211));
        let vertical:Vec<_>=[0,3,6].iter().flat_map(|&i|parts[i].positions.iter().map(|v|v[1])).collect();
        assert_eq!(hash(&vertical),0x277a8052d2c9d57c,"all rolling sheet/crest Y coordinates unchanged");
        let mut roots=Vec::new();
        for i in [0,3] {
            let p=&parts[i].positions;
            for r in [0usize,101,701,p.len()-1] {
                let n=if r==0||r==p.len()-1 {1}else{20};
                for v in &p[r..r+n] {roots.extend_from_slice(v);}
            }
        }
        assert_eq!(hash(&roots),0x2707083a8a4cb55c,"exact rooted ends and bearing rings");
        let support:Vec<_>=parts.iter().flat_map(|p|p.positions.iter()).filter(|v|v[1]<1.)
            .flat_map(|v|v.iter().copied()).collect();
        assert_eq!(hash(&support),0x928bf3128b702482,"no ground-support vertex moves");
        let mut crown_roots=Vec::new();
        for (i,n) in [(16,18),(17,16),(28,18),(29,16)] {
            for v in &parts[i].positions[..1+5*n] {crown_roots.extend_from_slice(v);}
        }
        assert_eq!(hash(&crown_roots),0xf9033acf1f4ffc9a,"horn/fork attachment geometry exact");
        let lateral=Vec3::new(0.524,0.,0.852).normalize();
        for (i,old,sign,dist) in [
            (16,Vec3::new(6.47671,129.29375,-41.74855),-1.,5.),
            (17,Vec3::new(-25.26456,121.16666,-37.25264),-1.,4.),
            (28,Vec3::new(42.95379,130.99576,14.96590),1.,5.),
            (29,Vec3::new(23.15883,119.48889,44.26196),1.,4.)] {
            let tip=Vec3::from_array(*parts[i].positions.last().unwrap());
            let delta=tip-old;
            assert!(delta.y.abs()<0.001);
            assert!((delta.dot(lateral)*sign-dist).abs()<0.01);
            assert!((delta-lateral*delta.dot(lateral)).length()<0.01,
                "spread the distal crown, not its height or forward rake");
        }
        // Optical anchors stay put; more blade-like luminous geometry,
        // existing dark socket and independent visibility gates remain.
        let f=Vec3::new(-0.852108,0.,0.52336595);
        for (i,expect) in [(11,Vec3::new(-24.768461,91.874699,-1.803768)),
                           (14,Vec3::new(-7.042006,91.872142,27.057213))] {
            let p=&parts[i]; assert_eq!(p.name,"tiny pointed spectral gaze");
            let center=p.positions.iter().map(|&v|Vec3::from_array(v)).sum::<Vec3>()/p.positions.len() as f32;
            assert!(center.abs_diff_eq(expect,0.001));
            let span=|axis:Vec3|{
                let (lo,hi)=p.positions.iter().map(|&v|Vec3::from_array(v).dot(axis))
                    .fold((f32::INFINITY,f32::NEG_INFINITY),|(lo,hi),v|(lo.min(v),hi.max(v)));
                hi-lo
            };
            assert!((1.15..=1.35).contains(&(span(f)/11.34)));
            assert!((0.75..=0.95).contains(&(span(Vec3::Y)/6.23)));
            assert!(span(f)/span(Vec3::Y)>2.3);
        }
    }

    #[test]
    fn kettlurk_water_volume_continues_smoothly_through_real_loft_elbows() {
        let mut abrupt = 0usize;
        let mut volumes = 0;
        for p in KETTLURK.parts.iter().filter(|p|
            matches!(p.name.as_str(), "interwoven current" | "upper current arm" | "webbed palm")) {
            volumes += 1;
            let rings = (p.positions.len() - 2) / 20;
            for ring in 0..rings-1 {
                for side in 0..20 {
                    let i = 1 + ring*20 + side;
                    let d = Vec3::from_array(p.normals[i]).dot(Vec3::from_array(p.normals[i+20]));
                    if d < 0.8 { abrupt += 1; }
                    if p.name == "interwoven current" && volumes == 1 {
                        assert!(d > 0.75, "primary wave cannot fold through a nearly reversed surface normal");
                    }
                    if p.name=="upper current arm" {
                        assert!(d>0.92,"complete single curtain must bend smoothly through former wrist seam");
                    }
                }
            }
        }
        assert_eq!(volumes, 4);
        // The rejected native ice-like model had 283 abrupt normal jumps.
        // Keep the rounded flow continuous, including the inner elbow.
        assert!(abrupt <= 25, "abrupt loft normal jumps: {abrupt}");
    }


    #[test]
    fn kettlurk_upright_crown_breaking_crest_and_tapered_wash_are_real_geometry() {
        let parts=&KETTLURK.parts;
        let primary=parts.iter().find(|p|p.name=="interwoven current").unwrap();
        let mask=parts.iter().find(|p|p.name=="angular water mask").unwrap();
        let crest=parts.iter().filter(|p|p.name=="raised blade of spiral foam")
            .max_by(|a,b|a.positions.iter().map(|p|p[1]).fold(0.,f32::max)
                .total_cmp(&b.positions.iter().map(|p|p[1]).fold(0.,f32::max))).unwrap();
        let crest_top=crest.positions.iter().map(|p|p[1]).fold(0.,f32::max);
        // The broad native breaker sits below TWO separate visible horns
        // and their forks, rather than swallowing the flat crown.
        assert!((114.5 .. 116.).contains(&crest_top));
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        // The former auto-derived actual neck pivot is now an explicit
        // Kettlurk-specific animation anchor. It stays seated within the
        // real body breaker and thinner head mask, not in empty space.
        let pivot=[1.6215024,94.65283,-11.145286];
        assert!(inside(primary,pivot) && inside(mask,pivot));
        let apron=parts.iter().filter(|p|p.name=="raised blade of spiral foam")
            .min_by(|a,b|a.positions.iter().map(|p|p[1]).fold(0.,f32::max)
                .total_cmp(&b.positions.iter().map(|p|p[1]).fold(0.,f32::max))).unwrap();
        let inner=parts.iter().filter(|p|p.name=="interwoven current").nth(1).unwrap();
        // The lowest spreading wash now extends beyond the primary
        // sheet, as a continuous rooted splash. Both actual basal caps
        // meet within one source unit. Every higher ring intersects
        // the main sheet; substantial contact with the inner sheet
        // precludes an independent falling tube.
        assert!(Vec3::from_array(apron.positions[0]).distance(
            Vec3::from_array(*primary.positions.last().unwrap()))<1.);
        for ring in apron.positions[1..apron.positions.len()-1].chunks_exact(18).skip(5) {
            assert!(ring.iter().filter(|&&v|inside(primary,v)).count()>=2,
                "every upper falling-water section meets the primary current");
        }
        assert!(apron.positions.iter().filter(|&&v|inside(primary,v)).count()>=200);
        assert!(apron.positions.iter().filter(|&&v|inside(inner,v)).count()>=60);
        // The apron banks along the actual travel direction. A world x/z
        // bounding-box ratio would incorrectly count a rotated, thinner
        // cross-section as a thicker plug. Measure opposing points on the
        // actual authored rings instead; middle sections are thinner than
        // the existing broad foot-level wash.
        for ring in [5usize,10,15,20,25] {
            let diameters=(0..9).map(|j| {
                let i=1+18*ring+j;
                Vec3::from_array(apron.positions[i]).distance(Vec3::from_array(apron.positions[i+9]))
            });
            let minor=diameters.clone().fold(f32::INFINITY,f32::min);
            let major=diameters.fold(0.,f32::max);
            let expected=match ring {5=>0.47..0.50,10=>0.43..0.48,15=>0.47..0.52,20=>0.55..0.60,25=>0.47..0.51,_=>unreachable!()};
            assert!(expected.contains(&(minor/major)) && minor<36.,"the flared wash stays a thin cross-section");
            if matches!(ring,15|20) {assert!(minor<27.,"actual trough midsheet is not a solid abdomen");}
        }
        for part in parts.iter().filter(|p|p.name=="tiny pointed spectral gaze" || p.name=="narrow angular spectral eye socket") {
            let contact=part.positions.iter().filter(|&&v|inside(mask,v)).count();
            assert!(contact>=if part.name=="tiny pointed spectral gaze" {10} else {25},"actual eye remains seated in flattened crest, not floating");
        }
        let width=|ring:usize|(0..9).map(|i|{
            let j=1+18*ring+i;
            Vec3::from_array(apron.positions[j]).distance(Vec3::from_array(apron.positions[j+9]))
        }).fold(0.,f32::max);
        assert!((0.78..0.83).contains(&(width(26)/width(5))) && (0.70..0.75).contains(&(width(27)/width(5))) && (0.51..0.56).contains(&(width(28)/width(5))),"the lower wave must flare into a continuous broad triangular splash");
        // The lower return is now a shallow spindrift ribbon: fewer
        // high shin-like vertices, more of its actual sheet in the pool,
        // and real contact in both the living apron and original foot.
        for joint in ["foot_left","foot_right"] {
            let leg=parts.iter().find(|p|p.name=="lower current leg"&&p.joint==joint).unwrap();
            let foot=parts.iter().find(|p|p.name=="braced water foot"&&p.joint==joint).unwrap();
            assert!(leg.positions.iter().filter(|&&v|inside(apron,v)).count()>90);
            assert!(leg.positions.iter().filter(|&&v|inside(foot,v)).count()>115);
            assert!(leg.positions.iter().filter(|v|v[1]>14.).count()<200);
            assert!(leg.positions.iter().filter(|v|v[1]<8.).count()>180);
        }
        for joint in ["left","right"] {
            let arm=parts.iter().find(|p|p.name=="upper current arm"&&p.joint==joint).unwrap();
            let diameters=(0..10).map(|i|{
                let j=1+20*17+i;
                Vec3::from_array(arm.positions[j]).distance(Vec3::from_array(arm.positions[j+10]))
            });
            let minimum=diameters.clone().fold(f32::INFINITY,f32::min);
            let maximum=diameters.fold(0.,f32::max);
            assert!(minimum<1.85 && (20. ..30.).contains(&maximum) && minimum/maximum<0.082,
                "upper current stays broad but thins to an actual flowing sheet");
        }

        for joint in ["crest","crest_right"] {
            let horn=parts.iter().find(|p|p.name=="swept horn"&&p.joint==joint).unwrap();
            let fork=parts.iter().find(|p|p.name=="forked crown crest"&&p.joint==joint).unwrap();
            assert!(horn.positions.iter().filter(|v|v[1]>crest_top).count()>160);
            assert!(fork.positions.iter().filter(|v|v[1]>crest_top).count()>80);
            assert!(horn.positions.iter().filter(|&&v|inside(mask,v)).count()>60);
            assert!(fork.positions.iter().filter(|&&v|inside(mask,v)).count()>40);
        }
        // The main waterfall narrows into a shallow wash at its lower
        // bearing rings rather than keeping a torus-like tube diameter.
        let diameter=|ring:usize|(0..10).map(|j| {
            let a=1+20*ring+j;
            Vec3::from_array(primary.positions[a]).distance(Vec3::from_array(primary.positions[a+10]))
        }).sum::<f32>()/10.;
        // Immutable a1f84ff7 midspan mean 46.748260; the broad major
        // axis remains fixed while the normal is intentionally slimmer.
        assert!((0.90..=0.97).contains(&(diameter(17)/46.748260)) && diameter(29)>1.4*diameter(17),
            "an open travelling trough narrows markedly above its flared wash, not a swollen body");
        // Keep the actual untouched low wash, not its former ratio to
        // a deliberately reduced middle. Old r35 was 27.837923.
        assert!(diameter(35)<29. && (diameter(35)-27.837923).abs()<0.001
            && diameter(35)<0.63*46.748260,
            "the original low sheet tapers to the same grounded wash envelope");
        // Real source ring centers descend monotonically. Its high
        // wave lip leans forward by at least 40 units relative to the
        // middle body; the inner sheet itself has no returning loop.
        let center=|p:&Part,r:usize|p.positions[1+20*r..1+20*(r+1)].iter()
            .map(|&v|Vec3::from_array(v)).sum::<Vec3>()/20.;
        for stream in [primary,inner] {
            for r in 0..36 {assert!(center(stream,r).y>center(stream,r+1).y);}
        }
        let faceward=|v:Vec3|-0.852*v.x+0.524*v.z;
        assert!(faceward(center(primary,2))-faceward(center(primary,17))>40.);
        assert!(faceward(center(inner,2))-faceward(center(inner,34))>20.);
        let points=parts.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let (lo,hi)=crate::species_rig::point_bounds(points);
        // Exact344 native showed a tiny crown swallowed by an almost
        // circular torso. Intentional silhouette rebuild increases total
        // height and real shoulder depth, but never moves the raw feet or
        // any motion-owner hinge. The new measured envelope is explicit.
        assert!(lo.abs_diff_eq(Vec3::new(-91.6961,0.,-58.09369),0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(95.29504,133.6138,57.12847),0.0001));
        // The actual d5e native arms formed a humanoid silhouette. Upper
        // side currents should now overlap the central breaker, while
        // preserving the original distal owners and a flared low wash.
        let body_points:Vec<_>=parts.iter().filter(|p|p.joint=="body")
            .flat_map(|p|p.positions.iter()).collect();
        for angle in [30_f32,-30.,90.,-90.] {
            let (sn,cs)=angle.to_radians().sin_cos();
            let project=|v:&[f32;3]|v[0]*cs-v[2]*sn;
            for joint in ["left","right"] {
                let arm=parts.iter().find(|p|p.name=="upper current arm"&&p.joint==joint).unwrap();
                let mut outside=0;let mut total=0;
                for v in arm.positions.iter().filter(|v|(25. ..=65.).contains(&v[1])) {
                    let (lo,hi)=body_points.iter().filter(|w|(w[1]-v[1]).abs()<2.).map(|w|project(w))
                        .fold((f32::INFINITY,f32::NEG_INFINITY),|(lo,hi),x|(lo.min(x),hi.max(x)));
                    let h=project(v);
                    if lo.is_finite() {total+=1;if h<lo-3.||h>hi+3. {outside+=1;}}
                }
                assert!(outside*2<total,"do not recreate an independent upper limb at {angle}: {joint} {outside}/{total}");
                // The thin side stream really stays seated through several
                // physical upper rings, not just floating beside the body.
                for r in [3usize,8,13,18] {
                    let ring=&arm.positions[1+20*r..1+20*(r+1)];
                    assert!(ring.iter().filter(|&&v|[primary,inner,mask,apron].iter().any(|p|inside(p,v))).count()>=6);
                }
            }
        }

        let mask_top=mask.positions.iter().map(|v|v[1]).fold(0.,f32::max);
        // A higher plunging foam lip overhangs the original mask rather than
        // reading as a separate animal muzzle. The original two swept
        // horns and both forks still rise beyond this raised sheet.
        assert!((111. ..113.).contains(&mask_top) && (3. ..4.5).contains(&(crest_top-mask_top)));
        // The actual whitecap plunges in front of the spectral face rather
        // than the former animal-head-and-shoulders silhouette.
        let forward=|p:&Part|p.positions.iter().filter(|v|v[1]>93.)
            .map(|v|-0.852*v[0]+0.524*v[2]).fold(f32::NEG_INFINITY,f32::max);
        assert!(forward(crest)>forward(mask)+17.);
        for joint in ["crest","crest_right"] {
            let horn=parts.iter().find(|p|p.name=="swept horn"&&p.joint==joint).unwrap();
            let fork=parts.iter().find(|p|p.name=="forked crown crest"&&p.joint==joint).unwrap();
            assert!(horn.positions.iter().map(|v|v[1]).fold(0.,f32::max)>mask_top+13.);
            assert!(fork.positions.iter().map(|v|v[1]).fold(0.,f32::max)>mask_top);
        }
        // Both first three articulated arm rings still sit on the
        // actual bearing water/mask, not a floating visual pivot.
        let inner=parts.iter().filter(|p|p.name=="interwoven current").nth(1).unwrap();
        for (joint,min_contact) in [("left",40),("right",13)] {
            let arm=parts.iter().find(|p|p.name=="upper current arm"&&p.joint==joint).unwrap();
            let contact=arm.positions[1..61].iter().filter(|&&v|[primary,inner,mask].iter().any(|p|inside(p,v))).count();
            assert!(contact>=min_contact);
            let tip=format!("tip_{joint}");
            let fingers:Vec<_>=parts.iter().filter(|p|p.name=="curved web finger"&&p.joint==tip).collect();
            assert_eq!(fingers.len(),3);
            for digit in fingers {
                assert!(digit.positions[..97].iter().filter(|&&v|inside(arm,v)).count()>=12,
                    "each torn whitewater streamer must retain real closed-volume side-sheet contact");
            }
        }
    }
    #[test]
    fn tactunnel_has_five_real_blunt_lobes_and_clean_violet_face_and_spades() {
        let parts=&TACTUNNEL.parts;
        assert_eq!(parts.len(),25);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),12_646);
        let pad=parts.iter().find(|p|p.name=="five-lobed recessed star nose").unwrap();
        assert_eq!(pad.joint,"head");
        let radius=|q:&[f32;3]|q[0].hypot((q[1]-32.0)/0.91);
        let ring=pad.positions[1..pad.positions.len()-1].chunks_exact(60)
            .max_by(|a,b|a.iter().map(&radius).sum::<f32>().total_cmp(&b.iter().map(&radius).sum::<f32>())).unwrap();
        let r=ring.iter().map(radius).collect::<Vec<_>>();
        assert_eq!((0..60).filter(|&i|r[i]>r[(i+59)%60]&&r[i]>r[(i+1)%60]).count(),5);
        let lip=pad.positions.iter().map(|p|p[2]).fold(f32::NEG_INFINITY,f32::max);
        assert!((2.4..3.0).contains(&(lip-pad.positions.last().unwrap()[2])));
        assert!(pad.pigments.last().unwrap().iter().sum::<f32>()<0.15);
        assert_eq!(parts.iter().filter(|p|p.name=="long curved ivory digging claw").count(),6);
        assert_eq!(parts.iter().filter(|p|p.name=="small pale hind claw").count(),4);
        assert_eq!(parts.iter().filter(|p|p.name=="small tucked violet mole ear").count(),2);
        assert!(parts.iter().filter(|p|p.joint.starts_with("foot_")||(p.joint=="head"&&p.name!=pad.name))
            .flat_map(|p|&p.pigments).all(|w|w[1]<=0.15));
    }

    #[test]
    fn snowplow_beasts_have_four_ribbed_spring_legs_never_literal_wheels() {
        for (species,count) in [("scraplow",36),("plowzer",48)] {
            let parts=SNOWPLOW_BEASTS.parts.iter().filter(|p|p.species==species).collect::<Vec<_>>();
            assert_eq!(parts.len(),count);
            assert!(parts.iter().all(|p|!p.name.contains("wheel")));
            let peaks=|r:&[f32]|r.windows(3).filter(|w|w[1]>w[0]&&w[1]>w[2]).count();
            for joint in ["foot_left","foot_right","hind_left","hind_right"] {
                let boot=parts.iter().find(|p|p.name=="wide articulated tread boot"&&p.joint==joint).unwrap();
                let ankle=parts.iter().find(|p|p.name=="ribbed spring ankle"&&p.joint==joint).unwrap();
                assert!(boot.positions.iter().any(|p|p[1]==0.0));
                let h=boot.positions[1..boot.positions.len()-1].chunks_exact(24)
                    .map(|r|r.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max)).collect::<Vec<_>>();
                let w=ankle.positions[1..ankle.positions.len()-1].chunks_exact(16)
                    .map(|r|r.iter().map(|p|p[0]).fold(f32::NEG_INFINITY,f32::max)
                        -r.iter().map(|p|p[0]).fold(f32::INFINITY,f32::min)).collect::<Vec<_>>();
                assert!(peaks(&h)>=3,"actual raised boot treads");
                assert!(peaks(&w)>=3,"actual corrugated spring ankle");
            }
            assert_eq!(parts.iter().filter(|p|p.name=="short curled exhaust-like tail").count(),1);
            assert_eq!(parts.iter().filter(|p|p.name=="swept armored crest blade").count(),if species=="plowzer"{2}else{0});
        }
    }

    #[test]
    fn rimefoil_four_broad_spatial_sails_read_from_both_oblique_sides() {
        let wings=DRAGONFLIES.parts.iter().filter(|p|p.species=="rimefoil"&&p.name.starts_with("mature taut white foil wing")).collect::<Vec<_>>();
        assert_eq!(wings.len(),4);
        for wing in wings {
            assert!(matches!(wing.joint.as_str(),"tip_left"|"tip_right"));
            let mut surface=0.0_f32;
            let mut projected=[0.0_f32;2];
            for tri in wing.indices.chunks_exact(3) {
                let [a,b,c]=[tri[0],tri[1],tri[2]].map(|i|Vec3::from_array(wing.positions[i as usize]));
                let cross=(b-a).cross(c-a)*0.5;
                surface+=cross.length();
                for (i,sign) in [-1.0_f32,1.0].into_iter().enumerate() {
                    projected[i]+=cross.dot(Vec3::new(sign*0.8,0.25,0.55)).abs();
                }
            }
            assert!(surface>7_000.0,"broad two-sided physical membrane");
            assert!(projected.iter().all(|&a|a>2_100.0),"sail cannot vanish edge-on at native oblique angles");
            assert!(wing.pigments.iter().filter(|w|w[0]>0.60).count()>400);
        }
    }

    #[test]
    fn vergloom_has_long_matted_dark_grooves_and_tiny_native_hidden_gaze() {
        let parts = &VERGLOOM.parts;
        assert_eq!(parts.len(), 64);
        assert_eq!(parts.iter().map(|p| p.positions.len()).sum::<usize>(), 16456);
        let locks = parts.iter().filter(|p| p.name == "matted beard strand").collect::<Vec<_>>();
        assert_eq!(locks.len(), 5);
        assert!(locks.iter().flat_map(|p| &p.positions).any(|v| v[1] < 20.));
        let black = locks.iter().flat_map(|p| &p.pigments).filter(|w|
            1. - w.iter().sum::<f32>() > 0.45).count();
        assert!(black > 150, "actual near-black long strand grooves");
        let horns = parts.iter().filter(|p| p.name == "rough shoulder twig spur");
        assert!(horns.flat_map(|p| &p.positions).any(|v| v[1] >= 80.));
        let mut m = Model::new([[255;3], [123,181,82], [41,82,74], [0;3]], Gaze::for_species("vergloom"));
        assert!(super::super::forest::sculpt(&mut m, "vergloom"));
        assert_eq!(m.eyes.len(), 1);
        let eye_ink = m.owners.iter().zip(&m.mesh.colors).filter(|(j,_)| **j >= crate::regional_species::EYES)
            .map(|(_,c)| c).collect::<Vec<_>>();
        assert!(!eye_ink.is_empty());
        assert!(eye_ink.iter().all(|c| c[1] < 0.2), "iris must not be a bright green cartoon eye");
        assert!(eye_ink.iter().any(|c| c[0] > 0.9), "white catchlight remains visible");
    }

    #[test]
    fn polarisma_mature_tapered_streamers_have_seated_roots_and_own_light_hem() {
        let p:Vec<_>=AURORAS.parts.iter().filter(|p|p.species=="polarisma").collect();
        let lens=p.iter().find(|p|p.name=="continuous four-point north-star living lens").unwrap();
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        for (side,tip) in [("left","tip_left"),("right","tip_right")] {
            let shoulder=p.iter().find(|p|p.name=="arched upper aurora shoulder sweep"&&p.joint==side).unwrap();
            let panels:Vec<_>=p.iter().filter(|p|p.name=="layered magnetic aurora curtain"&&p.joint==tip).collect();
            let hems:Vec<_>=p.iter().filter(|p|p.name=="folded inner pale current hem"&&p.joint==tip).collect();
            assert_eq!(panels.len(),3);assert_eq!(hems.len(),3);
            let width=|part:&Part,ring:usize|(0..13).map(|i|{
                let n=1+26*ring+i;
                Vec3::from_array(part.positions[n]).distance(Vec3::from_array(part.positions[n+13]))
            }).fold(0.,f32::max);
            for (panel,hem) in panels.iter().zip(hems) {
                assert!(width(panel,27)<0.58*width(panel,17));
                assert!(panel.positions.iter().filter(|&&v|inside(shoulder,v)||inside(lens,v)).count()>30);
                assert!(hem.positions.iter().filter(|&&v|inside(panel,v)).count()>300);
            }
            assert!((panels[0].positions.last().unwrap()[0].abs()-41.).abs()<0.01);
            assert!((panels[1].positions.last().unwrap()[0].abs()-58.).abs()<0.01);
        }
        let points=p.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let (lo,hi)=crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-78.55556,0.,-21.29702),0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(79.79437,117.99999,22.),0.0001));
    }

    #[test]
    fn north_star_aurora_family_keeps_four_cardinal_rays_and_real_adult_curtains() {
        for (species, expected) in [("sparkveil", 7), ("aurorill", 13), ("polarisma", 17)] {
            let parts = AURORAS.parts.iter().filter(|p| p.species == species).collect::<Vec<_>>();
            assert_eq!(parts.len(), expected);
            let star = parts.iter().find(|p| p.name == "continuous four-point north-star living lens").unwrap();
            assert_eq!(star.joint, "head");
            // The actual central convex-lens ring is 100 azimuthal samples.
            // Four radial maxima at exactly N/E/S/W, never the old 5-point
            // generic starfish silhouette. Protect all three evolutions.
            let mid = &star.positions[1701..1801];
            let radii = mid.iter().map(|p| p[0].hypot(p[1] - 68.)).collect::<Vec<_>>();
            let rays = (0..100).filter(|&i| radii[i] > radii[(i+99)%100]
                && radii[i] > radii[(i+1)%100]).collect::<Vec<_>>();
            assert_eq!(rays, vec![0,25,50,75]);
        }
        let adult = AURORAS.parts.iter().filter(|p| p.species == "polarisma"
            && p.name == "layered magnetic aurora curtain").collect::<Vec<_>>();
        assert_eq!(adult.len(), 6);
        for p in adult {
            assert!(matches!(p.joint.as_str(), "tip_left" | "tip_right"));
            assert!(p.pigments.iter().filter(|w|w[1] > w[2]).count() > 180);
            assert!(p.pigments.iter().filter(|w|w[2] > w[1]).count() > 580);
        }
    }

    #[test]
    fn sparkveil_has_native_cobalt_and_lime_bands_on_both_surfaces_of_its_electric_arcs() {
        let parts = AURORAS.parts.iter().filter(|p| p.species == "sparkveil").collect::<Vec<_>>();
        let lens = parts.iter().find(|p| p.name == "continuous four-point north-star living lens").unwrap();
        assert!(lens.pigments.iter().filter(|w| w[1] > 0.8).count() > 2500);
        assert!(lens.pigments.iter().filter(|w| w[2] > 0.8).count() > 600);
        let arcs = parts.iter().filter(|p| matches!(p.name.as_str(),
            "arched upper aurora shoulder sweep" | "layered magnetic aurora curtain")).collect::<Vec<_>>();
        assert_eq!(arcs.len(), 4);
        for p in arcs {
            let sides = if p.name == "arched upper aurora shoulder sweep" {23} else {26};
            let rings = p.pigments[1..p.pigments.len()-1].chunks_exact(sides);
            let majority: Vec<_> = rings.map(|r| r.iter().filter(|w| w[1] > w[2]).count() > sides/2).collect();
            assert!(p.pigments.iter().filter(|w| w[1] > 0.8).count() > 250);
            assert!(p.pigments.iter().filter(|w| w[2] > 0.8).count() > 290);
            assert!(majority.windows(2).filter(|r| r[0] != r[1]).count() >= 4,
                "each curved limb needs multiple actual alternating electrical bands, not a washed-out gradient");
        }
    }

    #[test]
    fn whitewhirl_banking_wings_have_wide_five_tip_arcs_and_pale_open_faces() {
        let parts=BUNTINGS.parts.iter().filter(|p|p.species=="whitewhirl").collect::<Vec<_>>();
        assert_eq!(parts.len(),25);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),13_908);
        for (joint,upper) in [("tip_left",false),("tip_right",true)] {
            let fan=parts.iter().filter(|p|p.name=="broad snow feather vane" && p.joint==joint).collect::<Vec<_>>();
            assert_eq!(fan.len(),5);
            let tips=fan.iter().map(|p|*p.positions.last().unwrap()).collect::<Vec<_>>();
            assert!(tips.windows(2).all(|p|(p[0][0]-p[1][0]).abs()>11.0));
            assert!((tips[0][0]-tips[4][0]).abs()>50.0);
            if upper {
                assert!(tips[1][1]>105.0 && tips[4][1]<85.0);
                assert!(tips.iter().all(|p|p[2]< -40.0));
            } else {
                assert!(tips[1][1]<8.0 && tips[4][1]>20.0);
                assert!(tips.iter().all(|p|p[2]>22.0));
            }
            assert!(fan.iter().skip(1).all(|p|p.pigments.iter().filter(|w|w[0]>0.6).count()>180));
        }
        let head = parts.iter().find(|p| p.name == "snow bunting rounded head").unwrap();
        let crown = head.positions.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max);
        assert_eq!(crown,82., "adult head grows within the original 108-unit wing span");
        assert!(head.pigments.iter().filter(|p| p.iter().sum::<f32>() < 0.35).count() > 100,
                "distinct source-black cheek patch, not a flat cyan bird");
        let tails = parts.iter().filter(|p|p.name == "attached tail feather streamer").collect::<Vec<_>>();
        assert_eq!(tails.len(),3);
        assert!(tails.windows(2).all(|p| (p[0].positions.last().unwrap()[2]-p[1].positions.last().unwrap()[2]).abs() >= 11.));
        for joint in ["tip_left","tip_right"] {
            let leading = parts.iter().find(|p| p.name == "broad snow feather vane" && p.joint == joint).unwrap();
            assert!(leading.pigments.iter().map(|p|p[2]).sum::<f32>()/leading.pigments.len() as f32 > 0.70,
                    "continuous indigo leading feather, native pale trailing fan");
        }
        let mut m=Model::new([[255;3],[66,222,255],[49,66,198],[0;3]],Gaze::for_species("whitewhirl"));
        assert!(super::super::wings::sculpt(&mut m,"whitewhirl"));
        assert_eq!(m.eyes.len(),1);
        assert_eq!(m.eyes[0].radius,9.);
        assert!(parts.iter().flat_map(|p|p.positions.iter()).all(|v| v[1]>0.0));
    }

#[test]
    fn burrowbill_round_cap_folded_wings_and_high_forked_tail_match_original_art() {
        let parts=BANK_SWALLOWS.parts.iter().filter(|p|p.species=="burrowbill").collect::<Vec<_>>();
        assert_eq!(parts.len(),20);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),10_294);
        assert!(parts.iter().all(|p|p.name!="swept swallow crown feather" && p.name!="golden swept cheek tuft"));
        assert_eq!(parts.iter().filter(|p|p.name=="rounded blue cap and golden ear patches").count(),1);
        let tails=parts.iter().filter(|p|p.name=="forked sickle tail feather").collect::<Vec<_>>();
        assert_eq!(tails.len(),2);
        assert!(tails.iter().all(|p|p.joint=="body" && p.positions.last().unwrap()[1]>=70.0));
        let x0=tails[0].positions.last().unwrap()[0];
        let x1=tails[1].positions.last().unwrap()[0];
        assert!((x0-x1).abs()>=54.0);
        let folded=parts.iter().filter(|p|p.name=="layered sickle-shaped primary vane").collect::<Vec<_>>();
        assert_eq!(folded.len(),8);
        for joint in ["tip_left","tip_right"] {
            assert_eq!(folded.iter().filter(|p|p.joint==joint).count(),4);
        }
        let warm=parts.iter().filter(|p|p.name.contains("vane") || p.name.contains("shoulder"))
            .flat_map(|p|p.pigments.iter()).filter(|w|w[1]>0.6).count();
        assert_eq!(warm,1424);
        let cheek = parts.iter().find(|p| p.name=="rounded blue cap and golden ear patches").unwrap();
        assert!(cheek.positions.iter().zip(&cheek.pigments).filter(|(p,w)|p[2]>25. && p[1]<65. && w[1]>0.6).count()>120);
        for tail in tails {
            assert!(tail.pigments.iter().filter(|w|w[2]>0.75).count()>650,
                "original blue feather with narrow rust streak, not orange horn");
        }
    }

    #[test]
    fn mosquitan_two_true_flight_membranes_and_two_annulated_feelers_match_packed_art() {
        let parts=MOSQUITAN.parts.iter().filter(|p|p.species=="mosquitan").collect::<Vec<_>>();
        assert_eq!(parts.len(),40);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),14_946);
        let wings=parts.iter().filter(|p|p.name=="broad venated primary flight membrane").collect::<Vec<_>>();
        let cuffs=parts.iter().filter(|p|p.name=="articulated compact flight hinge cuff").collect::<Vec<_>>();
        assert_eq!(wings.len(),2);
        assert_eq!(cuffs.len(),2);
        assert!(parts.iter().all(|p|p.name!="articulated narrow secondary membrane" && !p.name.contains("antenna comb") && p.name!="antenna dorsal ridge"));
        for (wing,tip) in [("left","tip_left"),("right","tip_right")] {
            let part=wings.iter().find(|p|p.joint==wing).unwrap();
            let cuff=cuffs.iter().find(|p|p.joint==tip).unwrap();
            assert_eq!(part.pigments.iter().filter(|w|w[0]>0.7).count(),540);
            let width=|p:&Part|p.positions.iter().map(|v|v[0]).fold(f32::NEG_INFINITY,f32::max)-p.positions.iter().map(|v|v[0]).fold(f32::INFINITY,f32::min);
            assert!(width(part)>69.0 && width(cuff)<19.0);
        }
        let feelers=parts.iter().filter(|p|p.name=="long bent segmented antenna").collect::<Vec<_>>();
        assert_eq!(feelers.len(),2);
        assert!(feelers.iter().all(|p|p.pigments.iter().filter(|w|w[1]>0.65).count()==65));
    }
    #[test]
    fn mosquitan_real_six_toe_support_and_front_leg_roots() {
        let parts:Vec<_>=MOSQUITAN.parts.iter().filter(|p|p.species=="mosquitan").collect();
        let reservoir=parts.iter().find(|p|p.name=="expanded four-pleat reservoir abdomen").unwrap();
        let thorax=parts.iter().find(|p|p.name=="hunched pressurized thorax").unwrap();
        let min=|p:&Part|p.positions.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min);
        assert!(min(reservoir)>6.);
        let toes:Vec<_>=parts.iter().filter(|p|p.name=="hooked toe").collect();
        assert_eq!(toes.len(),6);
        for toe in toes {assert_eq!(min(toe),0.61914);}
        let inside=|part:&Part,v:[f32;3]| {
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();
            let mut hit=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue;}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5 {hit+=1;}
            }
            hit%2==1
        };
        let legs:Vec<_>=parts.iter().filter(|p|p.name=="long angular pressure-hunter leg").collect();
        assert_eq!(legs.len(),6);
        for leg in legs {
            assert!(leg.positions.iter().filter(|&&v|inside(thorax,v)||inside(reservoir,v)).count()>28);
            assert!(leg.pigments.iter().any(|w|w[1]>0.7));
        }
        let lance=parts.iter().find(|p|p.name=="long pressure lance proboscis").unwrap();
        assert!(lance.pigments.iter().any(|w|w[1]>0.75));
        assert!(lance.pigments.iter().any(|w|w[2]>0.75));
        assert_eq!(lance.joint,"jaw");
    }

    #[test]
    fn driftpeg_has_five_upright_snow_pegs_and_four_independent_planted_paws() {
        let parts=FENCES.parts.iter().filter(|p|p.species=="driftpeg").collect::<Vec<_>>();
        assert_eq!(parts.len(),37);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),14_126);
        assert_eq!(parts.iter().filter(|p|p.name.starts_with("snow-capped vertical grown ice peg")).count(),4);
        assert_eq!(parts.iter().filter(|p|p.name=="highest central snowy dorsal ice peg").count(),1);
        assert!(parts.iter().all(|p|!p.name.starts_with("snow-capped ice rail") && !p.name.contains("juvenile ice cheek ear")));
        for side in ["left","right"] {
            for (end,joint) in [("front",format!("foot_{side}")),("hind",format!("hind_{side}"))] {
                let paw=parts.iter().find(|p|p.name==format!("broad planted snowy paw {side} {end}")).unwrap();
                let leg=parts.iter().find(|p|p.name==format!("short thick quadrupedal ice leg {side} {end}")).unwrap();
                assert_eq!(paw.joint,joint);
                assert_eq!(leg.joint,joint);
                assert!(paw.positions.iter().any(|p|p[1]==0.0));
                let z=paw.positions.iter().map(|v|v[2]).sum::<f32>()/paw.positions.len() as f32;
                assert!(if end=="front" {z>20.0} else {z< -15.0});
            }
        }
        for p in parts.iter().filter(|p|p.name.contains("grown ice peg") || p.name.contains("dorsal ice peg")) {
            let lo=p.positions.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min);
            let hi=p.positions.iter().map(|v|v[1]).fold(f32::NEG_INFINITY,f32::max);
            assert!(hi-lo>30.0);
            assert!(p.pigments.iter().filter(|w|w[0]>0.8).count()>60);
        }
    }
    #[test]
    fn fencicle_and_rimeguard_have_longitudinal_open_slats_and_four_real_feet() {
        for (name,n,vertices,parts_count,mature) in [("fencicle",2,14_114,40,false),("rimeguard",3,14_507,44,true)] {
            let parts=FENCES.parts.iter().filter(|p|p.species==name).collect::<Vec<_>>();
            assert_eq!(parts.len(),parts_count);
            assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),vertices);
            assert_eq!(parts.iter().filter(|p|p.name.starts_with("tall grown corner snow peg")).count(),4);
            assert_eq!(parts.iter().filter(|p|p.name.starts_with("high central arch support snow peg")).count(),if mature {2} else {0});
            for side in ["left","right"] {
                let slats=parts.iter().filter(|p|p.name.starts_with("longitudinal ") && p.name.contains(side)).collect::<Vec<_>>();
                assert_eq!(slats.len(),n);
                let mut intervals=Vec::new();
                for p in slats {
                    assert_eq!(p.joint,"body");
                    let a=p.positions.first().unwrap();
                    let b=p.positions.last().unwrap();
                    assert!((a[2]-b[2]).abs()>if mature {80.0} else {67.0});
                    assert!((a[0]-b[0]).abs()<0.01);
                    let z=(a[2]+b[2])*0.5;
                    let middle=p.positions.iter().filter(|v|(v[2]-z).abs()<1.5).collect::<Vec<_>>();
                    let center=middle.iter().map(|v|v[1]).sum::<f32>()/middle.len() as f32;
                    let rise=center-(a[1]+b[1])*0.5;
                    assert!(if mature {rise>14.0} else {(1.3..1.7).contains(&rise)});
                    let lo=middle.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min);
                    let hi=middle.iter().map(|v|v[1]).fold(f32::NEG_INFINITY,f32::max);
                    intervals.push((lo,hi));
                }
                for pair in intervals.windows(2) {
                    assert!(pair[1].0-pair[0].1>if mature {7.0} else {11.0},"true open gap between longitudinal slats");
                }
                for (end,joint) in [("front",format!("foot_{side}")),("hind",format!("hind_{side}"))] {
                    let paw=parts.iter().find(|p|p.name==format!("wide four-footed snowy paw {side} {end}")).unwrap();
                    assert_eq!(paw.joint,joint);
                    assert!(paw.positions.iter().any(|v|v[1]==0.0));
                }
            }
        }
    }
    #[test]
    fn sludgeski_single_dirty_snowbank_mantle_one_jagged_horn_and_two_skis() {
        let p=SLUDGESKI.parts.iter().filter(|p|p.species=="sludgeski").collect::<Vec<_>>();
        assert_eq!(p.len(),24);
        assert_eq!(p.iter().map(|p|p.positions.len()).sum::<usize>(),10_574);
        assert_eq!(p.iter().filter(|p|p.name=="single draped scalloped road-salt snow mantle").count(),1);
        assert_eq!(p.iter().filter(|p|p.name=="single swept jagged dark slush horn").count(),1);
        let horn=p.iter().find(|p|p.name=="single swept jagged dark slush horn").unwrap();
        assert_eq!(horn.joint,"crest");
        assert_eq!(horn.positions[0],[-4.0,77.0,-3.0]);
        assert!(horn.positions.iter().any(|v|v[1]>=108.0));
        assert!(horn.pigments.iter().filter(|w|w[2]>0.6).count()>450);
        let mantle=p.iter().find(|p|p.name=="single draped scalloped road-salt snow mantle").unwrap();
        assert_eq!(mantle.joint,"body");
        assert_eq!(mantle.positions.len(),2011);
        assert!(mantle.pigments.iter().filter(|w|w[0]>0.65).count()>1000);
        assert!(mantle.pigments.iter().filter(|w|w[2]>0.6).count()>600);
        assert!(p.iter().all(|p|!p.name.contains("piled shoulder snow") && !p.name.contains("rear sculpted slush gait leg")));
        assert_eq!(p.iter().filter(|p|p.name=="elongated articulated upturned ice ski").count(),2);
        assert_eq!(p.iter().filter(|p|p.name=="front slush leg on ski foot").count(),2);
        assert_eq!(p.iter().filter(|p|p.name.contains("crystal tooth")).count(),3);
        assert!(p.iter().all(|p|!p.joint.starts_with("hind_")));
    }
    #[test]
    fn snow_bunting_family_keeps_two_native_feather_fans_and_attached_streamers() {
        for (name, count) in [("snowpip", 6), ("squallfin", 10), ("whitewhirl", 10)] {
            let selected = BUNTINGS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.iter().filter(|p| p.name == "broad snow feather vane").count(), count);
            assert_eq!(selected.iter().filter(|p| p.name == "curved leading wing and shoulder").count(), 2);
            assert_eq!(selected.iter().filter(|p| p.name.contains("attached tail feather")).count(), 3);
        }
    }

    #[test]
    fn valorythm_keeps_four_rich_gold_electrode_discs_and_golden_conductor_crest() {
        let parts=RHYTHM.parts.iter().filter(|p|p.species=="valorythm").collect::<Vec<_>>();
        let gold=|p:&Part|p.pigments.iter().filter(|w|w[1]>w[0].max(w[2]).max((1.-w[0]-w[1]-w[2]).max(0.))).count();
        let palms=parts.iter().filter(|p|p.name=="electrode palm").collect::<Vec<_>>();
        assert_eq!(palms.len(),4);
        for p in palms {
            assert!((12..=16).contains(&(gold(p)*100/p.pigments.len())),"gold disk must read across the ivory palm");
        }
        let crest=parts.iter().find(|p|p.name=="sweeping rhythm crest").unwrap();
        assert!((44..=51).contains(&(gold(crest)*100/crest.pigments.len())));
        let torso=parts.iter().find(|p|p.name=="elastic two-lobe torso").unwrap();
        assert!((14..=18).contains(&(gold(torso)*100/torso.pigments.len())));
    }

    #[test]
    fn valorythm_mature_exposed_shanks_and_splayed_lower_electrodes_are_rooted() {
        let parts:Vec<_>=RHYTHM.parts.iter().filter(|p|p.species=="valorythm").collect();
        let body=parts.iter().find(|p|p.name=="elastic two-lobe torso").unwrap();
        assert!(body.positions.iter().all(|v|v[1]>=23.9));
        let inside=|part:&Part,v:[f32;3]| {
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();
            let mut hit=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue;}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5 {hit+=1;}
            }
            hit%2==1
        };
        for leg in parts.iter().filter(|p|p.name=="resilient foot shank") {
            let foot=parts.iter().find(|p|p.joint==leg.joint&&p.name=="planted padded foot").unwrap();
            assert!(leg.positions.iter().filter(|&&v|inside(body,v)).count()>80);
            assert!(leg.positions.iter().filter(|&&v|inside(foot,v)).count()>60);
        }
        for side in ["left","right"] {
            let lower=parts.iter().find(|p|p.joint==side&&p.name=="rhythm arm"&&p.positions.iter().all(|q|q[1]<42.)).unwrap();
            let joint=format!("tip_{side}");
            let palm=parts.iter().find(|p|p.joint==joint&&p.name=="electrode palm"&&p.positions.iter().all(|q|q[1]<45.)).unwrap();
            assert!(lower.positions.iter().filter(|&&v|inside(body,v)).count()>60);
            assert!(lower.positions.iter().filter(|&&v|inside(palm,v)).count()>90);
            let sign=if side=="left"{-1.}else{1.};
            let digits:Vec<_>=parts.iter().filter(|p|p.joint==joint&&p.name=="padded electrode digit"&&p.positions.iter().all(|q|q[1]<53.)).collect();
            assert_eq!(digits.len(),3);
            assert!(digits.iter().any(|p|p.positions.last().unwrap()[0]*sign>58.),
                "lower hand visibly angled away from upper one");
        }
    }

    #[test]
    fn verdigrim_has_high_canine_head_real_ore_knuckles_heavy_tail_and_live_mandible() {
        let parts:Vec<_>=VERDIGRIM.parts.iter().filter(|p|p.species=="verdigrim").collect();
        assert_eq!(parts.len(),20);
        assert!(parts.iter().map(|p|p.positions.len()).sum::<usize>()<=16500);
        let part=|name:&str|parts.iter().find(|p|p.name==name).copied().unwrap();
        let extent=|p:&Part,axis:usize|p.positions.iter().map(|v|v[axis]).fold((f32::INFINITY,f32::NEG_INFINITY),|(lo,hi),x|(lo.min(x),hi.max(x)));
        let skull=part("massive mineral wolf skull");let chest=part("deep massive chest and neck");let tail=part("single fused nugget tail");
        assert!(extent(skull,1).1>110. && extent(skull,1).0>73.);
        assert!(extent(chest,1).0<=31. && extent(chest,1).1>=104.);
        assert!(extent(tail,1).0<10. && extent(tail,1).1>72. && extent(tail,2).0<=-88.);
        assert_eq!(tail.joint,"brush");
        let jaw=part("articulated living canine mandible");assert_eq!(jaw.joint,"jaw");assert!(extent(jaw,2).1>96.);
        let ears:Vec<_>=parts.iter().filter(|p|p.name=="angular copper wolf ear").collect();assert_eq!(ears.len(),2);
        assert!(ears.iter().all(|p|extent(p,1).1>=125. && extent(p,1).0<=97.));
        let paws:Vec<_>=parts.iter().filter(|p|p.name=="grounded nugget-knuckle paw").collect();assert_eq!(paws.len(),4);
        for paw in paws {let (lo,hi)=extent(paw,1);assert!(lo.abs()<0.001 && hi>=20.);
            if paw.joint.starts_with("foot_") {
                let center=if paw.joint.ends_with("left"){-27.}else{27.};
                let forward=|x:f32|paw.positions.iter().filter(|p|(p[0]-center-x).abs()<2.5 && (5.0..12.).contains(&p[1])).map(|p|p[2]).fold(f32::NEG_INFINITY,f32::max);
                // Three actual toe peaks, with two geometry channels. Not
                // three purely painted lines or an isolated circular pad.
                assert!(forward(-12.)>forward(-6.)+2.0 && forward(0.)>forward(-6.)+2.0);
                assert!(forward(0.)>forward(6.)+2.0 && forward(12.)>forward(6.)+2.0);
            }
        }
        let mut colors=[0;3];for p in parts {for w in &p.pigments {let i=if w[2]>w[0].max(w[1]){2}else if w[1]>w[0]{1}else{0};colors[i]+=1;}}
        // Copper and green remain broad dominant regions, white highlights
        // remain selective. Normal/shiny remapping still uses native inks.
        assert!(colors[0]>200 && colors[1]>4000 && colors[2]>2000);
    }

    #[test]
    fn verdigrim_float_copper_has_green_crust_across_actual_rear_high_points() {
        let parts=&VERDIGRIM.parts;
        assert_eq!(parts.len(),20);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),16178);
        let all=parts.iter().flat_map(|p|&p.pigments);
        let dominant_green=all.clone().filter(|w|w[2]>w[1].max(w[0])).count();
        let dominant_copper=all.filter(|w|w[1]>w[2].max(w[0])).count();
        assert!(dominant_green>10_000&&dominant_copper>4_000);
        let rear=|name:&str| {
            let p=parts.iter().find(|p|p.name==name).unwrap();
            let visible=p.positions.iter().zip(&p.pigments)
                .filter(|(p,_)| p[2]<0.&&p[1]>50.);
            let green=visible.clone().filter(|(_,w)|w[2]>w[1]).count();
            let copper=visible.filter(|(_,w)|w[1]>w[2]).count();
            (green,copper)
        };
        let (green, copper)=rear("continuous floated-copper body");
        assert!(green>190&&copper>100&&green>copper,
            "rear body must visibly oxidize, not orange with green only below");
        let (green, copper)=rear("single fused nugget tail");
        assert!(green>230&&copper>60&&green>copper*2);
        for p in parts.iter().filter(|p|p.name=="rounded copper shoulder nugget") {
            let visible=p.positions.iter().zip(&p.pigments)
                .filter(|(p,_)|p[0].abs()>16.&&p[1]>65.);
            assert!(visible.clone().filter(|(_,w)|w[2]>w[1]).count()>115);
            assert!(visible.filter(|(_,w)|w[1]>w[2]).count()>150,
                "large exposed copper lobe remains inside real green patina");
        }
    }

    #[test]
    fn native_sturgeon_sculpts_keep_four_barbels_and_unequal_animated_tail() {
        for (name, dorsal) in [("scutlet", 3), ("barbelisk", 5)] {
            let selected = STURGEON.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.iter().filter(|p| p.name == "pendant sensory barbel").count(), 4);
            assert_eq!(selected.iter().filter(|p| p.name == "dorsal scute").count(), dorsal);
            assert_eq!(selected.iter().filter(|p| p.name.contains("heterocercal tail lobe") && p.joint == "tip_right").count(), 2);
            let pectoral = selected.iter().filter(|p| p.name == "broad ray-bearing pectoral fin").collect::<Vec<_>>();
            assert_eq!(pectoral.len(), 2);
            assert!(pectoral.iter().all(|p| matches!(p.joint.as_str(), "foot_left" | "foot_right")));
        }
    }

    #[test]
    fn barbelisk_armor_is_swept_and_fins_are_true_thin_blades() {
        let parts:Vec<_>=STURGEON.parts.iter().filter(|p|p.species=="barbelisk").collect();
        assert_eq!(parts.len(),28);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),15850);
        let extent=|p:&Part,axis:usize|p.positions.iter().map(|v|v[axis]).fold((f32::INFINITY,f32::NEG_INFINITY),|(lo,hi),x|(lo.min(x),hi.max(x)));
        let surfaces=|name:&str|parts.iter().copied().filter(|p|p.name==name).collect::<Vec<_>>();
        for p in surfaces("dorsal scute") {
            let root=p.positions[0];let crown=p.positions.iter().max_by(|a,b|a[1].total_cmp(&b[1])).unwrap();
            assert!(crown[2]<root[2]-12. && crown[1]>root[1]+15.);
        }
        for p in surfaces("broad ray-bearing pectoral fin") {
            let (lo,hi)=extent(p,0);assert!(hi-lo>44.);
            let x=if p.joint=="foot_left"{-33.}else{33.};
            let cross=p.positions.iter().filter(|v|(v[0]-x).abs()<1.).collect::<Vec<_>>();
            assert!(cross.len()>20);
            let residual:Vec<_>=cross.iter().map(|v|v[1]+0.22*v[2]).collect();
            let range=residual.iter().copied().fold((f32::INFINITY,f32::NEG_INFINITY),|(lo,hi),n|(lo.min(n),hi.max(n)));
            assert!(range.1-range.0<6.,"blade must stay thin across its actual cambered section");
        }
        let upper=surfaces("long upper heterocercal tail lobe")[0];let lower=surfaces("short lower heterocercal tail lobe")[0];
        assert!(extent(upper,1).1>82. && extent(lower,1).0<25.);
        assert!(extent(upper,0).1-extent(upper,0).0<12. && extent(lower,0).1-extent(lower,0).0<12.);
        for p in surfaces("pendant sensory barbel") {let (lo,hi)=extent(p,0);assert!(hi-lo<5.);}
    }

    #[test]
    fn native_pine_evolutions_keep_exact_resin_organs_and_anatomical_owners() {
        for (name, scales, lamps, buds) in [("pinit", 4, 0, 1), ("pitchwick", 0, 2, 0), ("pyropine", 3, 3, 0)] {
            let selected = PINES.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.iter().filter(|p| p.name == "overlapping cone scale").count(), scales);
            assert_eq!(selected.iter().filter(|p| p.name == "closed resin lantern organ").count(), lamps);
            assert_eq!(selected.iter().filter(|p| p.name == "single unlit resin bud").count(), buds);
            assert!(selected.iter().filter(|p| p.name == "closed resin lantern organ")
                .all(|p| matches!(p.joint.as_str(), "tip_left" | "tip_right" | "crest_right")));
        }
    }

    #[test]
    fn pitchwick_two_young_flames_have_pointed_silhouette_and_pale_cores() {
        let parts=PINES.parts.iter().filter(|p|p.species=="pitchwick").collect::<Vec<_>>();
        let lights=parts.iter().filter(|p|p.name=="closed resin lantern organ").collect::<Vec<_>>();
        assert_eq!(lights.len(),2);
        for p in lights {
            let (lo,hi)=p.positions.iter().fold((f32::INFINITY,f32::NEG_INFINITY),
                |(lo,hi),v|(lo.min(v[1]),hi.max(v[1])));
            let span=|t:f32| {
                let (lo_x,hi_x)=p.positions.iter().filter(|v|((v[1]-lo)/(hi-lo)-t).abs()<0.05)
                    .fold((f32::INFINITY,f32::NEG_INFINITY),|(lo,hi),v|(lo.min(v[0]),hi.max(v[0])));
                hi_x-lo_x
            };
            assert!(span(0.8)<0.65*span(0.25),"{} must taper toward the actual tongue",p.joint);
            for side in [-1.,1.] {
                assert!(p.positions.iter().zip(&p.pigments).filter(|(v,w)|
                    (v[2]-12.)*side>1.&&w[0]>0.55).count()>20);
            }
        }
        assert_eq!(parts.iter().filter(|p|p.name=="scalloped living pine whorl").count(),3);
    }

    #[test]
    fn pyropine_has_tapered_flame_tongues_and_front_resin_seams() {
        let parts=PINES.parts.iter().filter(|p|p.species=="pyropine").collect::<Vec<_>>();
        for p in parts.iter().filter(|p| p.name=="closed resin lantern organ") {
            let (lo,hi)=p.positions.iter().fold((f32::INFINITY,f32::NEG_INFINITY),
                |(lo,hi),v|(lo.min(v[1]),hi.max(v[1])));
            let span=|t:f32| {
                let (lo_x,hi_x)=p.positions.iter().filter(|v|((v[1]-lo)/(hi-lo)-t).abs()<0.05)
                    .fold((f32::INFINITY,f32::NEG_INFINITY),|(lo,hi),v|(lo.min(v[0]),hi.max(v[0])));
                hi_x-lo_x
            };
            assert!(span(0.8)<0.55*span(0.25),"{} rounded bulb instead of flame tongue",p.joint);
        }
        let scales=parts.iter().filter(|p|p.name=="overlapping cone scale").collect::<Vec<_>>();
        assert_eq!(scales.len(),3);
        assert!(scales.iter().all(|p|p.pigments.iter().filter(|w|w[1]>0.5).count()>8));
    }

    #[test]
    fn pyropine_lantern_white_core_wraps_both_sides_and_rear_scales_are_real() {
        let parts = PINES.parts.iter().filter(|p| p.species == "pyropine").collect::<Vec<_>>();
        assert_eq!(parts.len(), 22);
        assert!(parts.iter().map(|p|p.positions.len()).sum::<usize>() < 16_500);
        let lanterns = parts.iter().filter(|p| p.name == "closed resin lantern organ");
        for p in lanterns {
            let mid = p.positions.iter().map(|p| p[2]).fold((f32::INFINITY, f32::NEG_INFINITY),|a,z|(a.0.min(z),a.1.max(z)));
            let center = (mid.0+mid.1)*0.5;
            for side in [-1.,1.] {
                assert!(p.positions.iter().zip(&p.pigments).filter(|(v,w)| (v[2]-center)*side > 1. && w[0] > 0.58).count()>30,
                    "{} must retain a pale tapered core in both native views",p.joint);
            }
        }
        let scales=parts.iter().filter(|p|p.name=="rear overlapping resin-edged cone scale").collect::<Vec<_>>();
        assert_eq!(scales.len(),3);
        for p in scales {
            assert_eq!(p.joint,"body");
            assert!(p.positions.iter().all(|v|v[2]<0.));
            assert!(p.pigments.iter().filter(|w|w[1]>0.5).count()>8);
        }
    }

    #[test]
    fn nibbin_has_original_dark_dorsal_stripe_bright_cheeks_and_dark_inner_brush() {
        let parts=SEED_CHEEKS.parts.iter().filter(|p|p.species=="nibbin").collect::<Vec<_>>();
        for name in ["continuous seed-belly and shoulders","sculpted seed cheek skull and brow"] {
            let p=parts.iter().find(|p|p.name==name).unwrap();
            assert!(p.positions.iter().zip(&p.pigments)
                .filter(|(v,w)|v[2]< -2.&&v[0].abs()<6.&&w[2]>0.5).count()>45);
            assert!(p.positions.iter().zip(&p.pigments)
                .filter(|(v,w)|v[2]< -2.&&v[0].abs()>14.&&w[1]>0.65).count()>40);
            assert!(p.positions.iter().zip(&p.pigments)
                .filter(|(v,w)|v[2]>12.&&w[0]>0.7).count()>125);
        }
        let tail=parts.iter().find(|p|p.name=="continuous curled striped brush").unwrap();
        assert_eq!(tail.joint,"brush");
        assert!(tail.pigments.iter().filter(|w|w[2]>0.5).count()>300);
        assert!(tail.pigments.iter().filter(|w|w[1]>0.65).count()>500);
    }

    #[test]
    fn seed_cheek_family_has_original_armor_progression_and_limb_owners() {
        for (name, parts, vertices, armor) in [
            ("nibbin", 11, 6810, 0),
            ("cacheek", 20, 11824, 1),
            ("furrowbank", 22, 12944, 3),
        ] {
            let selected = SEED_CHEEKS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), parts);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), vertices);
            assert_eq!(selected.iter().filter(|p| p.name.contains("armor band") || p.name.contains("cache shell")).count(), armor);
            assert_eq!(selected.iter().filter(|p| p.name == "continuous curled striped brush" && p.joint == "brush").count(), 1);
            assert_eq!(selected.iter().filter(|p| p.name == "sculpted seed cheek skull and brow" && p.joint == "head").count(), 1);
            for owner in ["body", "head", "foot_left", "foot_right", "brush"] {
                assert!(selected.iter().any(|p| p.joint == owner), "{name}: absent {owner}");
            }
            if name == "nibbin" {
                for owner in ["left","right"] {
                    assert!(selected.iter().any(|p| p.joint == owner));
                }
            } else {
                for owner in ["hind_left", "hind_right"] {
                    assert!(selected.iter().any(|p| p.joint == owner));
                }
                assert_eq!(selected.iter().filter(|p| p.name == "long ivory digging claw").count(), 6);
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }

    #[test]
    fn milkweed_family_preserves_closed_valves_and_distinct_sail_canopies() {
        for (name, parts, vertices, valves, sails, crown) in [
            ("podlet", 8, 5678, 2, 0, 0),
            ("flossail", 10, 7158, 0, 2, 0),
            ("parafloss", 21, 11814, 0, 2, 1),
        ] {
            let selected = MILKWEED.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), parts);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), vertices);
            assert_eq!(selected.iter().filter(|p| p.name == "curved articulated pod valve").count(), valves);
            assert_eq!(selected.iter().filter(|p| matches!(p.name.as_str(),"triangular silk sail half" | "rounded silk bloom side fan")).count(), sails);
            assert_eq!(selected.iter().filter(|p| p.name == "raised mature central floss lobe").count(), crown);
            for owner in ["head", "body", "foot_left", "foot_right", "left", "right", "crest", "crest_right"] {
                assert!(selected.iter().any(|p| p.joint == owner), "{name}: absent {owner}");
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }

    #[test]
    fn podlet_has_a_swept_split_pod_and_real_crest_valves_on_the_surface() {
        let parts = MILKWEED.parts.iter().filter(|p| p.species == "podlet").collect::<Vec<_>>();
        assert_eq!(parts.len(), 8);
        let pod = parts.iter().find(|p| p.name == "whole curved milkweed pod and split dorsal rib").unwrap();
        let tip = pod.positions.iter().max_by(|a,b| a[1].total_cmp(&b[1])).unwrap();
        assert_eq!(*tip, [17.,76.,0.], "asymmetric pointed milkweed tip");
        let rear = pod.positions.iter().zip(&pod.pigments).filter(|(v,_)| v[2] < -4.);
        assert!(rear.clone().filter(|(_,w)| w[0] > 0.65).count() > 50);
        assert!(rear.filter(|(_,w)| w[2] > 0.8).count() > 350);
        for (name, side) in [("crest",-1.),("crest_right",1.)] {
            let valve = parts.iter().find(|p| p.joint == name).unwrap();
            assert_eq!(valve.name, "curved articulated pod valve");
            assert_eq!(valve.positions[0], [side*7.,16.,-2.], "exact original animated base hinge");
            assert!(valve.positions.iter().filter(|p| p[2] > 8. && (25. ..65.).contains(&p[1])).count() > 450,
                "the real split leaf blade must be on the visible surface, not embedded in the pod");
        }
        let (low, high) = crate::species_rig::point_bounds(parts.iter()
            .flat_map(|p| p.positions.iter().copied()).map(Vec3::from_array));
        assert!(low.abs_diff_eq(Vec3::new(-24.702,1.24,-17.96318),0.00001));
        assert!(high.abs_diff_eq(Vec3::new(25.11291,76.,17.5173),0.00001));
    }

    #[test]
    fn parafloss_has_three_elevated_broad_inked_silk_lobes_not_a_propeller() {
        let parts:Vec<_>=MILKWEED.parts.iter().filter(|p|p.species=="parafloss").collect();
        let fans:Vec<_>=parts.iter().filter(|p|p.name=="rounded silk bloom side fan").collect();
        assert_eq!(fans.len(),2);
        let rib_parts:Vec<_>=parts.iter().filter(|p|p.name.starts_with("grown ")&&p.name.ends_with(" rib")).collect();
        assert_eq!(rib_parts.len(),8);
        assert!(rib_parts.iter().all(|p|matches!(p.joint.as_str(),"crest"|"crest_right")&&p.pigments.iter().all(|w|w[2]>0.8)));
        for rib in &rib_parts {
            let fan=fans.iter().find(|p|p.joint==rib.joint).unwrap();
            let nearest=rib.positions.iter().flat_map(|a|fan.positions.iter().map(move |b|
                Vec3::from_array(*a).distance_squared(Vec3::from_array(*b)))).fold(f32::INFINITY,f32::min);
            assert!(nearest<0.16,"grown rib must remain in contact with its native membrane");
        }
        let span=|p:&Part,axis:usize|{let (a,b)=p.positions.iter().map(|q|q[axis]).fold((f32::INFINITY,f32::NEG_INFINITY),|r,x|(r.0.min(x),r.1.max(x)));b-a};
        for p in fans {
            assert!(span(p,1)>43.,"domed silk side fan must stand broad and high, not thin");
            assert!(p.positions.iter().any(|v|v[1]>104.));
            for direction in [-1.,1.] {
                let face=p.positions.iter().zip(&p.pigments).filter(|(v,_)|v[2]*direction>8.);
                assert!(face.clone().filter(|(_,w)|w[0]>0.70).count()>30,"white silk face on both views");
                assert!(face.clone().filter(|(_,w)|w[2]>0.65).count()>8,"dark structural rib on both views");
            }
        }
        let crown=parts.iter().find(|p|p.name=="raised mature central floss lobe").unwrap();
        assert!(span(crown,1)>39. && span(crown,0)>50.);
    }

    #[test]
    fn skeeterex_and_parafloss_keep_distinct_inked_mature_anatomy() {
        let mosquito:Vec<_>=MOSQUITOES.parts.iter().filter(|p|p.species=="skeeterex").collect();
        let cloak:Vec<_>=mosquito.iter().filter(|p|p.name=="upper hooked cloak"||p.name.starts_with("inner split cloak lobe")).collect();
        assert_eq!(cloak.len(),6);
        for bay in cloak {
            assert!(matches!(bay.joint.as_str(),"tip_left"|"tip_right"));
            assert!(bay.pigments.iter().filter(|w|w[1]>0.5).count()>400);
            assert!(bay.pigments.iter().filter(|w|w[2]>0.7).count()>250);
        }
        let face=mosquito.iter().find(|p|p.name=="facial exoskeleton").unwrap();
        assert!(face.positions.iter().any(|v|v[2]>45.));
        let milkweed:Vec<_>=MILKWEED.parts.iter().filter(|p|p.species=="parafloss").collect();
        let pendant=milkweed.iter().find(|p|p.joint=="head").unwrap();
        assert!(pendant.positions.iter().any(|v|v[2]>22.));
        let tips:Vec<_>=milkweed.iter().filter(|p|p.name=="inward hooked mature leaf tip").collect();
        assert_eq!(tips.len(),2);
        assert!(tips.iter().all(|p|p.positions.iter().all(|v|v[1]>=1.)));
    }

    #[test]
    fn clinklaw_has_broad_authored_metallic_clamps_without_changing_water_support() {
        let selected: Vec<_> = CRAYFISH.parts.iter().filter(|p|p.species=="clinklaw").collect();
        assert_eq!(selected.len(),34);
        for (owner,shape,count,height) in [
            ("tip_left","flattened claw palm",1,37.), ("tip_right","flattened claw palm",1,37.),
            ("tip_left","curved opposing claw finger",2,25.), ("tip_right","curved opposing claw finger",2,25.),
        ] {
            let plates: Vec<_> = selected.iter().filter(|p|p.joint==owner && p.name==shape).collect();
            assert_eq!(plates.len(),count);
            for p in plates {
                let (lo,hi)=crate::species_rig::point_bounds(p.positions.iter().copied().map(Vec3::from_array));
                assert!(hi.y-lo.y>height);
                assert!(p.pigments.iter().any(|v|v[0]>0.5));
                assert!(p.pigments.iter().any(|v|v[1]>0.90));
                assert!(p.pigments.iter().any(|v|v[2]>0.90));
            }
        }
        // Same physical support envelope and existing native joints.
        let (lo,hi)=crate::species_rig::point_bounds(selected.iter().flat_map(|p|p.positions.iter().copied()).map(Vec3::from_array));
        assert!(lo.distance(Vec3::new(-70.15511,0.,-87.))<0.0001);
        assert!(hi.distance(Vec3::new(70.15511,89.,90.))<0.0001);
        for owner in ["foot_left","foot_right","hind_left","hind_right"] {
            assert!(selected.iter().filter(|p|p.joint==owner).flat_map(|p|&p.positions).any(|v|v[1].abs()<0.0001));
        }
    }

    #[test]
    fn chorus_family_preserves_native_singing_resonators_and_webbed_anatomy() {
        for (name, count, verts, sacs) in [("chorip", 15, 12332, 1), ("choirbog", 16, 13666, 2)] {
            let selected = CHORUS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| matches!(p.name.as_str(), "single bell throat sac" | "inflated paired choir resonator") && p.joint == "head").count(), sacs);
            for owner in ["head", "body", "foot_left", "foot_right", "left", "right"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            assert_eq!(selected.iter().filter(|p| p.name == "continuous three-webbed rear foot").count(), 2);
            assert_eq!(selected.iter().filter(|p| p.name == "raised frog orbital crest").count(), 2);
            if name == "chorip" {
                let frills: Vec<_> = selected.iter().filter(|p| p.name == "swept jade cheek frill" && p.joint == "head").collect();
                assert_eq!(frills.len(), 2);
                for frill in frills {
                    assert!(frill.positions.iter().any(|p| p[0].abs() > 50. && p[1] > 74.));
                    assert!(frill.pigments.iter().any(|w| w[1] > 0.9));
                }
                let sac = selected.iter().find(|p| p.name == "single bell throat sac").unwrap();
                assert!(sac.positions.iter().any(|p| p[1] >= 69.));
                assert!(sac.positions.iter().any(|p| p[0].abs() >= 34.));
                // Exact longstanding neutral envelope: does not change
                // authentic-water support, scale or attachment pivots.
                let (lo, hi) = crate::species_rig::point_bounds(selected.iter().flat_map(|p| p.positions.iter().copied()).map(Vec3::from_array));
                assert!(lo.distance(Vec3::new(-55.44637, 1.59932, -40.44481)) < 0.0001);
                assert!(hi.distance(Vec3::new(55.51612, 93., 61.)) < 0.0001);
            } else {
                assert_eq!(selected.iter().filter(|p| p.name == "integrated tympanic cheek disk").count(), 2);
            }

            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn quill_brace_family_preserves_native_latching_keratin_and_articulated_brace() {
        for (name, bar) in [("bristub", "blunt ivory brace quill"), ("latchquill", "adult hooked quill bar")] {
            let selected = QUILL_BRACE.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), 45);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), 15938);
            assert_eq!(selected.iter().filter(|p| p.name == bar && p.joint == "body").count(), 15);
            assert_eq!(selected.iter().filter(|p| p.name == "tail brace locking quill" && p.joint == "brush").count(), 3);
            assert_eq!(selected.iter().filter(|p| p.name == "curved climbing claw").count(), 12);
            for owner in ["head", "body", "foot_left", "foot_right", "hind_left", "hind_right", "brush"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn tag_ducks_preserve_evolution_signal_crests_and_webbed_pivot_feet() {
        for (name, count, verts, crests) in [("tapduck", 27, 13726, 1), ("dartduck", 30, 14866, 2), ("greytag", 32, 15626, 4)] {
            let selected = TAG_DUCKS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name == "native signal crest feather").count(), crests);
            assert_eq!(selected.iter().filter(|p| p.name == "splayed three-toed continuous webbed foot").count(), 2);
            assert_eq!(selected.iter().filter(|p| p.name == "independent tag wing primary feather").count(), 6);
            for owner in ["head", "body", "foot_left", "foot_right", "left", "right", "tip_left", "tip_right", "crest"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            if name != "tapduck" {
                assert!(selected.iter().any(|p| p.joint == "crest_right"));
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn mayfly_hatch_preserves_venated_membranes_tripod_legs_and_split_cerci() {
        for (name, membrane) in [("mayquip", "small veined juvenile membrane"), ("hatchrush", "venated broad hatch membrane")] {
            let selected = MAYFLY_HATCH.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), 29);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), 15532);
            assert_eq!(selected.iter().filter(|p| p.name == membrane).count(), 4);
            assert_eq!(selected.iter().filter(|p| p.name == "jointed tapering insect leg").count(), 6);
            assert_eq!(selected.iter().filter(|p| p.name == "split insect tarsal claw").count(), 12);
            assert_eq!(selected.iter().filter(|p| p.name == "long paired annulated mayfly cercus").count(), 2);
            for owner in ["head", "body", "foot_left", "foot_right", "hind_left", "hind_right", "left", "right", "tip_left", "tip_right", "crest", "crest_right"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn curd_family_preserves_pressed_cheese_and_raised_batter_fist_anatomy() {
        for (name, count, verts, fists) in [("curdlet", 11, 10646, 0), ("squeakurd", 13, 14354, 2)] {
            let selected = CURDS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name == "asymmetrical folded cheese ear pull" && p.joint == "crest").count(), 2);
            assert_eq!(selected.iter().filter(|p| p.name == "fried batter fist with thumb and knuckle relief").count(), fists);
            assert_eq!(selected.iter().filter(|p| p.name == "flared soft curd toe").count(), 2);
            for owner in ["head", "body", "foot_left", "foot_right", "left", "right", "crest"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            if name == "squeakurd" {
                for owner in ["tip_left", "tip_right"] {
                    assert!(selected.iter().any(|p| p.joint == owner && p.name.contains("fried batter fist")));
                }
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn pipboom_has_dark_flattened_display_crests_and_chestnut_flanks() {
        let selected = PRAIRIE_DRUMS.parts.iter().filter(|p| p.species == "pipboom").collect::<Vec<_>>();
        let crest = selected.iter().filter(|p| p.name == "swept prairie display ear feather").collect::<Vec<_>>();
        assert_eq!(crest.len(), 2);
        for p in crest {
            assert!(p.pigments.iter().filter(|w| w[2] > 0.8).count() > 100);
            assert!(p.positions.iter().filter(|v| v[1] > 78. && v[1] < 86.).count() > 100);
        }
        let torso = selected.iter().find(|p| p.name == "barred rounded prairie chicken torso").unwrap();
        assert!(torso.positions.iter().zip(&torso.pigments).filter(|(v,w)| v[0].abs() > 15. && v[2] < 3. && w[2] > 0.7).count() > 50);
        assert_eq!(selected.iter().filter(|p| p.name == "individual stamping prairie toe").count(), 6);
    }
    #[test]
    fn prairie_drums_preserve_growing_barred_fans_and_booming_resonators() {
        for (name, count, verts, tail) in [("pipboom", 34, 13072, 5), ("boomruff", 36, 13916, 7), ("prairondo", 40, 15604, 11)] {
            let selected = PRAIRIE_DRUMS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name == "broad barred resonating tail rectrix" && p.joint == "body").count(), tail);
            assert_eq!(selected.iter().filter(|p| p.name == "inflated living booming throat resonator" && p.joint == "body").count(), 2);
            assert_eq!(selected.iter().filter(|p| p.name == "individual stamping prairie toe").count(), 6);
            for owner in ["head", "body", "foot_left", "foot_right", "left", "right", "crest", "crest_right"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn bluestem_family_preserves_three_stem_signal_roots_and_mature_sickle_blades() {
        for (name, count, verts, blades, crown) in [("bluestip", 23, 9506, 0, 0), ("stembolt", 29, 12602, 2, 0), ("prairion", 33, 14286, 2, 2)] {
            let selected = BLUESTEM.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name.contains("three-stem crown leaf")).count(), 3);
            assert_eq!(selected.iter().filter(|p| p.name == "mature swept outer crown vane").count(), crown);
            assert_eq!(selected.iter().filter(|p| p.name == "curved fighting grass blade").count(), blades);
            assert_eq!(selected.iter().filter(|p| p.name == "splayed gripping prairie root").count(), 6);
            for owner in ["head", "body", "foot_left", "foot_right", "left", "right", "crest", "crest_right"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            if name != "bluestip" {
                for owner in ["tip_left", "tip_right"] {
                    assert!(selected.iter().any(|p| p.joint == owner && p.name == "curved fighting grass blade"));
                }
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn bison_family_preserves_shaggy_hump_cloven_hooves_and_keratin_horns() {
        for (name, count, verts, locks) in [("sodcalf", 24, 11944, 2), ("rumblehide", 27, 13198, 4), ("thundraze", 29, 15998, 6)] {
            let selected = BISON.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name == "continuous layered shaggy high bison mane").count(), 1);
            assert_eq!(selected.iter().filter(|p| p.name == "swept shaggy shoulder mane lock").count(), locks);
            assert_eq!(selected.iter().filter(|p| p.name == "upturned solid keratin bison horn" && p.joint == "head").count(), 2);
            assert_eq!(selected.iter().filter(|p| p.name == "individual cloven bison hoof digit").count(), 8);
            for owner in ["head", "body", "foot_left", "foot_right", "hind_left", "hind_right", "brush"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            if name == "thundraze" {
                let mane = selected.iter().find(|p| p.name == "continuous layered shaggy high bison mane").unwrap();
                assert!(mane.pigments.iter().filter(|p| p[1] > 0.8 && p[1] > p[2]).count() > 250);
                // The authored cap/ring grid preserves its physical
                // longitudinal ordering. In each of the 25 upper
                // cross-section columns, count exactly 3 separated
                // gold runs from rear to front (never disconnected dabs).
                assert_eq!(mane.pigments.len(),63*48+2);
                for azimuth in 0..=24 {
                    let mut runs=0;
                    let mut was_gold=false;
                    for ring in 0..63 {
                        let gold=mane.pigments[1+ring*48+azimuth][1]>0.8;
                        if gold && !was_gold { runs+=1; }
                        was_gold=gold;
                    }
                    assert_eq!(runs,3,"exact native three thunder planes at azimuth {azimuth}");
                }
                // Three distinct bright angular coat planes across
                // the actual upper hump, not scattered little spots.
                for center in [0.23,0.46,0.69] {
                    for side in [-1.,1.] {
                        assert!(mane.positions.iter().zip(&mane.pigments).filter(|(p,w)|
                            p[0]*side>4. && p[1]>54. && ((p[2]+24.)/82.-center).abs()<0.11 && w[1]>0.8).count()>25);
                    }
                }

            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }

    #[test]
    fn rumblehide_has_ochre_temple_and_foreleg_planes_against_dark_mane() {
        let parts = BISON.parts.iter().filter(|p| p.species == "rumblehide").collect::<Vec<_>>();
        let skull = parts.iter().find(|p| p.name == "heavy tapering muzzle and horn-bearing skull").unwrap();
        let mane = parts.iter().find(|p| p.name == "continuous layered shaggy high bison mane").unwrap();
        let torso = parts.iter().find(|p| p.name == "continuous sloping bison shoulder and low rump").unwrap();
        for side in [-1., 1.] {
            assert!(skull.positions.iter().zip(&skull.pigments).filter(|(p,w)| p[0]*side>10. && p[1]>45. && w[1]>0.8).count()>130,
                "actual lateral gold cheek and brow must survive the opposing battle camera");
            assert!(skull.positions.iter().zip(&skull.pigments).filter(|(p,w)| p[0]*side>10. && w[2]>0.8).count()>80);
            assert!(mane.positions.iter().zip(&mane.pigments).filter(|(p,w)| p[0]*side>10. && w[2]>0.8).count()>220);
            assert!(torso.positions.iter().zip(&torso.pigments).filter(|(p,w)| p[0]*side>10. && p[1]>45. && w[1]>0.8).count()>50);
        }
        for leg in parts.iter().filter(|p| p.name == "weight bearing bison leg") {
            assert!(leg.pigments.iter().filter(|w| w[1]>0.8).count()>320);
            assert!(leg.pigments.iter().filter(|w| w[2]>0.8).count()>60);
        }
        for hoof in parts.iter().filter(|p| p.name == "individual cloven bison hoof digit") {
            assert!(hoof.positions.iter().zip(&hoof.pigments).filter(|(p,w)| p[1]<6. && w[0]>0.65).count()>10);
            assert!(hoof.pigments.iter().filter(|w| w[2]>0.8).count()>200);
        }
    }
    #[test]
    fn portabeau_young_sash_and_canvas_roll_are_visible_and_buckles_seated() {
        let parts=EVOLUTIONS.parts.iter().filter(|p|p.species=="portabeau").collect::<Vec<_>>();
        let sash=parts.iter().find(|p|p.name=="woven curved voyageur sash").unwrap();
        let torso=parts.iter().find(|p|p.name=="voyageur barrel torso").unwrap();
        for y in [31.,35.,39.] {
            let bound=|p:&Part|p.positions.iter().filter(|v|(v[1]-y).abs()<2.)
                .map(|v|v[2]).fold(f32::NEG_INFINITY,f32::max);
            assert!(bound(sash)>bound(torso)+2.);
        }
        let pack=parts.iter().find(|p|p.name=="rounded canoe pack").unwrap();
        let roll=parts.iter().find(|p|p.name=="canvas bedroll with cinches").unwrap();
        assert_eq!(pack.joint,"body");
        assert_eq!(roll.joint,"body");
        assert!(roll.positions.iter().zip(&roll.pigments).filter(|(v,w)|v[2]< -35.&&w[0]>0.55).count()>20);
        for side in [-1.,1.] {
            assert!(pack.positions.iter().filter(|v|(v[0]-side*17.).abs()<3.&&(v[1]-51.).abs()<4.&&v[2]< -39.).count()>8);
            assert!(roll.positions.iter().zip(&roll.pigments).filter(|(v,w)|v[0]*side>10.&&v[2]< -30.&&w[2]>0.6).count()>50);
        }
    }

    #[test]
    fn voyagear_sash_sits_outside_tapered_waist_in_both_battle_views() {
        let parts=EVOLUTIONS.parts.iter().filter(|p|p.species=="voyagear").collect::<Vec<_>>();
        let sash=parts.iter().find(|p|p.name=="woven curved voyageur sash").unwrap();
        let torso=parts.iter().find(|p|p.name=="voyageur barrel torso").unwrap();
        assert_eq!(sash.joint,"body");
        for y in [31.,35.,39.] {
            for side in [-1.,1.] {
                let bound=|p:&Part| p.positions.iter().filter(|v|(v[1]-y).abs()<2.)
                    .map(|v|side*v[2]).fold(f32::NEG_INFINITY,f32::max);
                assert!(bound(sash)>bound(torso)+2.,"sash hidden under the adult waist");
            }
        }
        for side in [-1.,1.] {
            assert!(sash.positions.iter().zip(&sash.pigments).filter(|(p,w)|p[2]*side>10.&&w[0]>0.6).count()>25);
            assert!(sash.positions.iter().zip(&sash.pigments).filter(|(p,w)|p[2]*side>10.&&w[2]>0.6).count()>60);
        }
    }

    #[test]
    fn zizalith_low_arched_reed_haven_has_pale_sill_and_teal_cross_braces() {
        let parts=RICE.parts.iter().filter(|p|p.species=="zizalith").collect::<Vec<_>>();
        let opening=parts.iter().find(|p|p.name=="inward turned hollow reed haven entrance").unwrap();
        assert_eq!(opening.joint,"head");
        let span=|axis:usize| {
            let (lo,hi)=opening.positions.iter().fold((f32::INFINITY,f32::NEG_INFINITY),
                |(lo,hi),v|(lo.min(v[axis]),hi.max(v[axis])));
            hi-lo
        };
        assert!(span(0)>1.5*span(1),"opening must be low and broad, not a round nozzle");
        assert!(opening.positions.iter().zip(&opening.pigments).filter(|(p,w)|p[1]<28.&&w[0]>0.40).count()>10);
        assert!(opening.positions.iter().zip(&opening.pigments).filter(|(p,w)|p[2]<31.&&w.iter().sum::<f32>()<0.45).count()>20);
        let hull=parts.iter().find(|p|p.name=="ribbed living grain hull").unwrap();
        assert!(hull.positions.iter().zip(&hull.pigments).filter(|(p,w)|p[2]>12.&&w[2]>0.75).count()>25);
        for side in [-1.,1.] {
            assert!(hull.positions.iter().zip(&hull.pigments).filter(|(p,w)|p[2]<0.&&side*p[0]>1.&&w[2]>0.75).count()>10);
        }
    }

    #[test]
    fn flourgeist_has_high_looped_drifts_and_low_pointed_tail() {
        let parts=MILL_SPIRITS.parts.iter().filter(|p|p.species=="flourgeist").collect::<Vec<_>>();
        for (joint,side) in [("tip_left",-1.),("tip_right",1.)] {
            let p=parts.iter().find(|p|p.name=="millstone bound trailing flour curl"&&p.joint==joint).unwrap();
            assert!(p.positions.iter().any(|v|v[0]*side>48.&&v[1]>70.));
            assert!(p.positions.iter().any(|v|v[0]*side>46.&&v[1]<17.));
            assert!(p.positions.iter().any(|v|(v[0]*side-39.).abs()<0.01&&(v[1]-51.).abs()<0.01&&(v[2]-3.).abs()<0.01));
        }
        let tail=parts.iter().find(|p|p.name=="long curling central flour-dust tail").unwrap();
        assert_eq!(tail.joint,"body");
        assert!(tail.positions.iter().any(|v|v[0]>23.&&v[1]<12.));
        assert!(tail.positions.iter().any(|v|v[1]< -4.5));
        assert!(parts.iter().all(|p|!p.joint.starts_with("foot_")));
    }

    #[test]
    fn mill_spirit_family_preserves_recessed_grinding_discs_and_ghost_flour_tendrils() {
        for (name, count, verts, stones, axles) in [("oatlet", 15, 10052, 0, 0), ("millimp", 16, 13884, 2, 2), ("flourgeist", 13, 12602, 2, 0)] {
            let selected = MILL_SPIRITS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name == "engraved recessed grinding millstone disc").count(), stones);
            assert_eq!(selected.iter().filter(|p| p.name == "square seated millstone axle spindle").count(), axles);
            for owner in ["head", "body", "left", "right", "crest"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            if name != "oatlet" {
                for owner in ["tip_left", "tip_right"] {
                    assert!(selected.iter().any(|p| p.joint == owner && p.name.contains("grinding millstone")));
                }
            }
            if name == "flourgeist" {
                assert!(!selected.iter().any(|p| p.joint.starts_with("foot_")));
                assert_eq!(selected.iter().filter(|p| p.name == "millstone bound trailing flour curl").count(), 2);
            } else {
                for owner in ["foot_left", "foot_right"] {
                    assert!(selected.iter().any(|p| p.joint == owner));
                }
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn twine_dragons_preserve_actual_trefoil_lasso_bights_and_grounded_foot_owners() {
        for (name, count, verts, arms) in [("knotlet", 11, 11228, 0), ("lasserp", 9, 11224, 2), ("knotitan", 14, 15570, 2)] {
            let selected = TWINE_DRAGONS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name == "genuine open looped rope arm bight").count(), arms);
            assert_eq!(selected.iter().filter(|p| p.name == "continuous three-bight over-under trefoil braid").count(), if name != "lasserp" { 1 } else { 0 });
            assert_eq!(selected.iter().filter(|p| p.name == "open over-under lasso body braid").count(), if name == "lasserp" { 1 } else { 0 });
            for owner in ["head", "body", "right", "tip_right", "crest", "crest_right"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            if name != "lasserp" {
                let min_y = selected.iter().flat_map(|p| p.positions.iter().map(|v| v[1])).fold(f32::INFINITY, f32::min);
                assert_eq!(min_y, 1.0);
                for owner in ["foot_left", "foot_right"] {
                    assert!(selected.iter().filter(|p| p.joint == owner).flat_map(|p| &p.positions).any(|p| p[1] == min_y));
                }
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn settkit_integrated_gold_mantle_and_navy_blaze_match_the_young_badger() {
        let parts=BADGERS.parts.iter().filter(|p|p.species=="settkit").collect::<Vec<_>>();
        let torso=parts.iter().find(|p|p.name=="continuous low badger body and dorsal force bands").unwrap();
        let crests=parts.iter().filter(|p|p.name=="curved raised shoulder force ridge").collect::<Vec<_>>();
        assert_eq!(crests.len(),2);
        assert!(torso.positions.iter().zip(&torso.pigments).filter(|(v,w)|v[1]>52.&&w[1]>0.65).count()>200);
        for p in crests {
            // Real mesh proximity to the curved actual body, rather
            // than a detachable closed tube above the animal's back.
            assert!(p.positions.iter().filter(|v|torso.positions.iter().any(|q|
                Vec3::from_array(**v).distance_squared(Vec3::from_array(*q))<9.)).count()>200);
        }
        let skull=parts.iter().find(|p|p.name=="tapered white-blaze navy-mask badger skull").unwrap();
        assert!(skull.positions.iter().zip(&skull.pigments).filter(|(v,w)|
            v[2]>32.&&v[0].abs()>8.&&w[2]>0.5).count()>100);
        assert!(skull.positions.iter().zip(&skull.pigments).filter(|(v,w)|
            v[2]>32.&&v[0].abs()<5.&&w[0]>0.65).count()>150);
    }

    #[test]
    fn badger_family_preserves_earth_shear_claws_orbital_roots_and_force_ridges() {
        for (name, count, verts, ridges, guards) in [("settkit", 23, 11824, 2, 0), ("braclaw", 27, 14032, 4, 2), ("riftmaul", 31, 16240, 6, 4)] {
            let selected = BADGERS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name == "curved raised shoulder force ridge").count(), ridges);
            assert_eq!(selected.iter().filter(|p| p.name == "curved force-bending forearm guard ridge").count(), guards);
            assert_eq!(selected.iter().filter(|p| p.name == "individual ivory earth-shear claw").count(), 6);
            assert_eq!(selected.iter().filter(|p| p.name == "integrated dark orbital cheek root").count(), 2);
            for owner in ["head", "body", "foot_left", "foot_right", "hind_left", "hind_right", "brush"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn braclaw_middle_mantle_mask_and_continuous_oblique_forearm_ridges() {
        let parts:Vec<_>=BADGERS.parts.iter().filter(|p|p.species=="braclaw").collect();
        let torso=parts.iter().find(|p|p.name=="continuous low badger body and dorsal force bands").unwrap();
        let skull=parts.iter().find(|p|p.name=="tapered white-blaze navy-mask badger skull").unwrap();
        assert!(torso.pigments.iter().filter(|w|w[1]>0.7).count()>425);
        assert!(skull.pigments.iter().filter(|w|w[2]>0.6).count()>260);
        for side in ["left","right"] {
            let joint=format!("foot_{side}");
            let arm=parts.iter().find(|p|p.joint==joint&&p.name=="powerful excavating forelimb").unwrap();
            let guard=parts.iter().find(|p|p.joint==joint&&p.name=="curved force-bending forearm guard ridge").unwrap();
            let min=guard.positions.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min);
            let max=guard.positions.iter().map(|v|v[1]).fold(f32::NEG_INFINITY,f32::max);
            assert!(min<21. && max>48.1,"oblique upper forearm ridge instead of circumferential cuff");
            assert!(guard.positions.iter().filter(|a|arm.positions.iter().any(|b|
                Vec3::from_array(**a).distance_squared(Vec3::from_array(*b))<4.)).count()>50);
            for claw in parts.iter().filter(|p|p.joint==joint&&p.name=="individual ivory earth-shear claw") {
                assert!(claw.pigments.iter().filter(|w|w[2]>0.7).count()>25);
                assert!(claw.pigments.iter().filter(|w|w[0]>0.7).count()>100);
            }
        }
    }

    #[test]
    fn riftmaul_native_asymmetric_wedge_forelimbs_and_fused_fur_plane() {
        let adult=BADGERS.parts.iter().filter(|p|p.species=="riftmaul").collect::<Vec<_>>();
        let fore=|joint|adult.iter().find(|p|p.name=="powerful excavating forelimb" && p.joint==joint).unwrap();
        let max_y=|p:&Part|p.positions.iter().map(|v|v[1]).fold(f32::NEG_INFINITY,f32::max);
        let left=fore("foot_left");let right=fore("foot_right");
        // The near elbow is cocked far above the opposite braced elbow.
        // The old identical mirrored capsule limbs differed by <.2 units.
        assert!(max_y(left)-max_y(right)>8.);
        for p in [left,right] {
            let min=p.positions.iter().map(|v|v[0]).fold(f32::INFINITY,f32::min);
            let max=p.positions.iter().map(|v|v[0]).fold(f32::NEG_INFINITY,f32::max);
            assert!(max-min>40., "broad wedge forelimb");
        }
        let torso=adult.iter().find(|p|p.name=="continuous low badger body and dorsal force bands").unwrap();
        assert!(torso.pigments.iter().filter(|w|w[1]>0.7).count()>350);
        let ridge_height=adult.iter().filter(|p|p.name=="curved raised shoulder force ridge")
            .map(|p|max_y(p)).fold(f32::NEG_INFINITY,f32::max);
        assert!(ridge_height-max_y(torso)<1., "natural surface-following fur ridges, not tall fins");
    }

    #[test]
    fn pendulop_preserves_weighted_return_curve_on_same_native_owner() {
        let selected = &PENDULOP.parts;
        assert_eq!(selected.len(), 14);
        assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), 10274);
        for part in ["long original golden pendulum return curve", "solid faceted blue pendulum weight"] {
            assert!(selected.iter().any(|p| p.name == part && p.joint == "right"));
        }
        assert_eq!(selected.iter().filter(|p| p.name == "long flattened leaping foot").count(), 2);
        assert_eq!(selected.iter().filter(|p| p.name == "rounded gold-cupped blue ear").count(), 2);
        assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
    }
    #[test]
    fn apple_family_preserves_lobed_pome_veined_leaves_and_sour_pressure_cheeks() {
        for (name, count, verts, cheeks) in [("crispip", 16, 9751, 0), ("cidermaw", 22, 13579, 2)] {
            let selected = APPLES.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name == "five-lobed dimpled ripe pome" && p.joint == "head").count(), 1);
            assert_eq!(selected.iter().filter(|p| p.name == "veined curved apple leaf blade").count(), 4);
            assert_eq!(selected.iter().filter(|p| p.name == "inflated fermentation pressure cheek").count(), cheeks);
            assert_eq!(selected.iter().filter(|p| p.name == "small connected fermentation foam curl").count(), cheeks * 2);
            for owner in ["head", "foot_left", "foot_right", "left", "right", "crest", "crest_right"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }







    #[test]
    fn beetynamo_real_open_root_arch_in_oblique_view_and_mature_crown_sprout() {
        let parts: Vec<_> = BEETS.parts.iter().filter(|p| p.species=="beetynamo").collect();
        assert_eq!(parts.len(),38);
        assert_eq!(parts.iter().filter(|p| p.name.starts_with("curving living root arch")).count(),2);
        let sprout=parts.last().unwrap();
        assert_eq!(sprout.name,"small swept mature crown sprout");
        assert_eq!(sprout.joint,"crest_right");
        assert_eq!(sprout.positions[0],[2.,78.,-1.]);
        assert_eq!(*sprout.positions.last().unwrap(),[11.,98.,-8.]);
        // Exact0787 native side rendered the mature leaves as narrow
        // overlapping bat wings. Six separately rooted, broad folded
        // fronds now occupy independent depth planes; the original
        // projection and source envelope remain unchanged.
        let span=|p:&Part,j:usize|p.positions.iter().map(|v|v[j]).fold(f32::NEG_INFINITY,f32::max)
            -p.positions.iter().map(|v|v[j]).fold(f32::INFINITY,f32::min);
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        for side in ["left","right"] {
            for i in 0..3 {
                let leaf=parts.iter().find(|p|p.name==format!("ribbed scalloped beet leaf {side}{i}")).unwrap();
                let stalk=parts.iter().find(|p|p.name==format!("curved beet leaf stalk {side}{i}")).unwrap();
                assert!(span(leaf,0)>50.&&span(leaf,1)>35.&&span(leaf,2)>16.);
                assert!(stalk.positions.iter().filter(|&&v|inside(leaf,v)).count()>85);
            }
        }
        let crown=parts.iter().find(|p|p.name=="small mature root crown face").unwrap();
        assert!(sprout.positions.iter().filter(|&&v|inside(crown,v)).count()>50);
        let points=parts.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let (lo,hi)=crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-54.000002,0.566541,-17.024009),0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(54.000002,101.782,25.14039),0.0001));

        // Evaluate the actual complete native mesh, not simply an
        // authored root primitive or painted circle. Rasterize the
        // orthographic projection into exactly sampled central rays.
        let mut m=Model::new([[255;3],[205,222,98],[82,49,115],[0;3]],Gaze::for_species("beetynamo"));
        assert!(super::super::forest::sculpt(&mut m,"beetynamo"));
        m.finish();
        for (angle,min_clear) in [(0.0_f32,210),(30.,205),(-30.,205),(45.,150),(-45.,150),(60.,15),(-60.,15)] {
            let (sin,cos)=angle.to_radians().sin_cos();
            let view=Vec3::new(sin,0.12,cos).normalize();
            let horizontal=Vec3::new(cos,0.,-sin);
            let vertical=view.cross(horizontal).normalize();
            let points:Vec<_>=m.mesh.positions.iter().map(|p| {
                let p=Vec3::from_array(*p);
                [100.*p.dot(horizontal),100.*p.dot(vertical)]
            }).collect();
            let mut hits=[[false;61];13];
            for tri in m.mesh.indices.chunks_exact(3) {
                let [a,b,c]=[tri[0],tri[1],tri[2]].map(|i|points[i as usize]);
                let den=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]);
                if den.abs()<0.0001 {continue;}
                let minx=a[0].min(b[0]).min(c[0]).ceil().max(-30.) as i32;
                let maxx=a[0].max(b[0]).max(c[0]).floor().min(30.) as i32;
                let miny=((a[1].min(b[1]).min(c[1])-24.)/2.).ceil().max(0.) as i32;
                let maxy=((a[1].max(b[1]).max(c[1])-24.)/2.).floor().min(12.) as i32;
                for j in miny..=maxy {
                    let y=(24+2*j)as f32;
                    for i in minx..=maxx {
                        let x=i as f32;
                        let u=((b[1]-c[1])*(x-c[0])+(c[0]-b[0])*(y-c[1]))/den;
                        let v=((c[1]-a[1])*(x-c[0])+(a[0]-c[0])*(y-c[1]))/den;
                        if u>=0. && v>=0. && u+v<=1. {hits[j as usize][(i+30)as usize]=true;}
                    }
                }
            }
            let clear:usize=hits.iter().filter(|r|r[0]&&r[60])
                .map(|r|r[20..=40].iter().filter(|&&hit|!hit).count()).sum();
            assert!(clear>=min_clear, "bounded actual clear root aperture at {angle}: {clear}");
        }
    }

    #[test]
    fn rumblehide_real_hoof_contact_and_distinct_flexed_hock_clearance() {
        let selected: Vec<_> = BISON.parts.iter().filter(|p| p.species == "rumblehide").collect();
        let minimum = |p: &Part| p.positions.iter().map(|v|v[1]).fold(f32::INFINITY, f32::min);
        let trunk=selected.iter().find(|p|p.name=="continuous sloping bison shoulder and low rump").unwrap();
        let mane=selected.iter().find(|p|p.name=="continuous layered shaggy high bison mane").unwrap();
        assert!(minimum(trunk)>17. && minimum(mane)>16.5, "actual shaggy belly clearance");
        assert!(mane.positions.iter().zip(&mane.pigments).filter(|(v,w)|v[1]>54. && w[2]>0.75).count()>180);
        assert!(mane.positions.iter().zip(&mane.pigments).filter(|(v,w)|v[1]>54. && w[1]>0.50).count()>200);
        let supports:Vec<_>=selected.iter().filter(|p| minimum(p)<1.00001).collect();
        assert_eq!(supports.len(),8);
        assert!(supports.iter().all(|p|p.name=="individual cloven bison hoof digit" && minimum(p)==1.));
        for (side, joint) in [(-1., "hind_left"),(1., "hind_right")] {
            let leg=selected.iter().find(|p|p.name=="weight bearing bison leg" && p.joint==joint).unwrap();
            assert_eq!(leg.positions[0], [side*17.,46.,-26.], "embedded rear root");
            assert_eq!(*leg.positions.last().unwrap(),[side*23.,8.,-31.],"exact original lower leg/hoof connection");
            let centers:Vec<_>=leg.positions[1..leg.positions.len()-1].chunks_exact(20)
                .map(|ring| ring.iter().map(|p|p[2]).sum::<f32>()/ring.len() as f32).collect();
            assert!(centers.iter().any(|z|*z < -33.5) && centers.iter().any(|z|*z > -28.5),
                "genuine flexed hock path, not a straight peg");
        }
        let mut m=Model::new([[255;3],[189,132,66],[74,49,24],[0;3]],Gaze::for_species("rumblehide"));
        assert!(super::super::mammals::sculpt(&mut m,"rumblehide"));
        let (lo,hi)=crate::species_rig::point_bounds(m.mesh.positions.iter().copied().map(Vec3::from_array));
        assert!(lo.abs_diff_eq(Vec3::new(-56.90174,1.,-66.63253),0.00001));
        assert!(hi.abs_diff_eq(Vec3::new(56.90174,94.1451,75.),0.00001));
        m.finish();
        let floor:Vec<_>=m.mesh.positions.iter().zip(&m.owners).filter(|(p,_)|p[1].abs()<0.000001)
            .map(|(_,owner)|*owner).collect();
        assert_eq!(floor.len(),8);
        for j in [LEFT_FOOT,RIGHT_FOOT,LEFT_HIND,RIGHT_HIND] {
            assert_eq!(floor.iter().filter(|&&owner|owner==j).count(),2);
        }
    }

    #[test]
    fn thundraze_real_cloven_support_and_visible_raised_ventral_clearance() {
        let selected: Vec<_> = BISON.parts.iter().filter(|p| p.species == "thundraze").collect();
        let minimum = |p: &Part| p.positions.iter().map(|v| v[1]).fold(f32::INFINITY,f32::min);
        let trunk = selected.iter().find(|p| p.name == "continuous sloping bison shoulder and low rump").unwrap();
        let cloak = selected.iter().find(|p| p.name == "continuous layered shaggy high bison mane").unwrap();
        assert!(minimum(trunk)>18. && minimum(cloak)>17., "actual belly and cloak clear the floor");
        // Exact native side/back view hid the original gold cheek and
        // showed uniform blunt horns. Keep a real broad cheek plane and
        // crisp ivory tips on both seated, physical horn roots.
        let skull=selected.iter().find(|p|p.name=="heavy tapering muzzle and horn-bearing skull").unwrap();
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        for side in [-1.,1.] {
            assert!(skull.positions.iter().zip(&skull.pigments).filter(|(v,w)|v[0]*side>10.&&v[1]>45.&&w[1]>0.8).count()>100);
            let horn=selected.iter().find(|p|p.name=="upturned solid keratin bison horn"&&p.positions[0][0]*side>0.).unwrap();
            assert!(horn.positions.iter().zip(&horn.pigments).filter(|(v,w)|v[1]>84.&&w[0]>0.65).count()>100);
            assert!(horn.positions.iter().filter(|&&v|inside(skull,v)).count()>30);
        }
        for toe in selected.iter().filter(|p|p.name=="individual cloven bison hoof digit") {
            assert!(toe.positions.iter().zip(&toe.pigments).filter(|(v,w)|v[1]<6.&&w[0]>0.65).count()>10);
        }

        let supports: Vec<_> = selected.iter().filter(|p| minimum(p)<1.).collect();
        assert_eq!(supports.len(),8);
        assert!(supports.iter().all(|p| p.name == "individual cloven bison hoof digit"
            && (minimum(p)-0.94922).abs()<0.00001), "actual toe tips own the exact former whole-model minimum");
        for joint in ["foot_left","foot_right","hind_left","hind_right"] {
            assert_eq!(supports.iter().filter(|p| p.joint==joint).count(),2);
        }
        let mut m=Model::new([[255;3],[255,197,49],[82,66,49],[0;3]],Gaze::for_species("thundraze"));
        assert!(super::super::mammals::sculpt(&mut m,"thundraze"));
        let (lo,hi)=crate::species_rig::point_bounds(m.mesh.positions.iter().copied().map(Vec3::from_array));
        assert!(lo.abs_diff_eq(Vec3::new(-67.66495,0.94922,-71.65216),0.00001));
        assert!(hi.abs_diff_eq(Vec3::new(67.66495,101.15947,78.),0.00001));
        m.finish();
        let floor: Vec<_> = m.mesh.positions.iter().zip(&m.owners).filter(|(p,_)|p[1].abs()<0.000001)
            .map(|(_,owner)|*owner).collect();
        assert_eq!(floor.len(),8);
        for j in [LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND] {
            assert_eq!(floor.iter().filter(|&&owner| owner==j).count(),2);
        }
    }

    #[test]
    fn barbelisk_adult_actual_side_armor_projects_and_shovel_tip_is_flat() {
        let parts: Vec<_> = STURGEON.parts.iter().filter(|p| p.species == "barbelisk").collect();
        let body = parts.iter().find(|p| p.name == "streamlined sturgeon trunk").unwrap();
        let plates: Vec<_> = parts.iter().filter(|p| p.name == "lateral scute").collect();
        assert_eq!(plates.len(), 10);
        for plate in plates {
            let side = plate.positions[0][0].signum();
            // Actual side-view triangle projection against the real hull.
            // A visible plate surface cannot be entirely buried in the
            // trunk; a real root remains overlapped on the inside.
            let visible = plate.positions.iter().filter(|p| !body.indices.chunks_exact(3).any(|tri| {
                let [a,b,c] = [tri[0],tri[1],tri[2]].map(|i| body.positions[i as usize]);
                let den=(b[2]-c[2])*(a[1]-c[1])+(c[1]-b[1])*(a[2]-c[2]);
                if den.abs()<0.000001 { return false; }
                let u=((b[2]-c[2])*(p[1]-c[1])+(c[1]-b[1])*(p[2]-c[2]))/den;
                let v=((c[2]-a[2])*(p[1]-c[1])+(a[1]-c[1])*(p[2]-c[2]))/den;
                if u<0. || v<0. || u+v>1. {return false;}
                let x=a[0]*u+b[0]*v+c[0]*(1.-u-v);
                (x-p[0])*side > 0.001
            })).count();
            assert!(visible>150 && visible<plate.positions.len(), "lateral plate must be exposed but rooted");
        }
        let head = parts.iter().find(|p| p.name == "long flattened sturgeon rostrum").unwrap();
        let last = &head.positions[1+31*32..1+32*32];
        let span=last.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max)
            - last.iter().map(|p|p[1]).fold(f32::INFINITY,f32::min);
        assert!(span<7., "real flattened mature shovel snout section");
        let mut m=Model::new([[255;3],[140,189,198],[49,82,140],[0;3]],Gaze::for_species("barbelisk"));
        assert!(super::super::aquatic::sculpt(&mut m,"barbelisk"));
        assert_eq!(m.eyes.len(),1);
        assert_eq!(m.eyes[0].height,48.);
        assert_eq!(m.eyes[0].radius,5.);
        assert_eq!(m.hinges[crate::regional_species::JAW], Some(Vec3::new(0.,28.,45.)));
        let lower: Vec<_> = m.mesh.positions.iter().zip(&m.owners)
            .filter(|(_,owner)|**owner == crate::regional_species::JAW).map(|(p,_)|p).collect();
        let yspan=lower.iter().map(|v|v[1]).fold(f32::NEG_INFINITY,f32::max)
            - lower.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min);
        assert!(yspan<8. && lower.iter().all(|p|p[0].abs()<12.),
                "real shallow ventral jaw remains centered on native hinge");
        assert!(m.mesh.positions.iter().zip(&m.owners).filter(|(_,owner)|**owner == crate::regional_species::EYES+1)
            .all(|(p,_)|p[2]<54. && p[0].abs()<23.));
    }

    #[test]
    fn marshrack_original_four_palminate_tines_and_hanging_browsing_bell() {
        let selected: Vec<_> = MOOSE.parts.iter().filter(|p| p.species == "marshrack").collect();
        let palms: Vec<_> = selected.iter().filter(|p| p.name == "scalloped rake palm").collect();
        assert_eq!(palms.len(), 2);
        for palm in palms {
            let rings: Vec<_> = palm.positions[1..palm.positions.len()-1].chunks_exact(28).collect();
            let heights: Vec<f32> = rings.iter().map(|r| r.iter().map(|v| v[1])
                .fold(f32::NEG_INFINITY, f32::max)).collect();
            let peaks: Vec<_> = (1..heights.len()-1).filter(|&i| heights[i] > heights[i-1] && heights[i] > heights[i+1]).collect();
            assert_eq!(peaks.len(), 4, "the adult has four connected palmate tines");
            for pair in peaks.windows(2) {
                let notch = heights[pair[0]..=pair[1]].iter().copied().fold(f32::INFINITY, f32::min);
                assert!(heights[pair[0]].min(heights[pair[1]])-notch > 9.0,
                        "genuine deep physical notches separate the four tines");
            }
            let mut depths: Vec<_> = rings.iter().map(|r| r.iter().map(|v|v[2]).fold(f32::NEG_INFINITY,f32::max)
                - r.iter().map(|v|v[2]).fold(f32::INFINITY,f32::min)).collect();
            depths.sort_by(f32::total_cmp);
            assert!(depths[depths.len()/2] < 10., "broad flattened antler palm rather than thick spikes");
            assert!(palm.pigments.iter().filter(|w| w.iter().sum::<f32>() < 0.7).count() > 100, "actual dark channels on the folded rack");
            assert!((heights.iter().copied().fold(f32::NEG_INFINITY, f32::max)-125.73155).abs()<0.00002,
                "exact existing native neutral height retained");
        }
        let bell = selected.iter().find(|p| p.name == "hanging root bell").unwrap();
        assert_eq!(bell.joint, "body");
        assert_eq!(*bell.positions.last().unwrap(), [0., 23., 59.]);
    }

    #[test]
    fn inverveil_original_thin_refraction_strata_and_dark_inverse_diamond() {
        let selected: Vec<_> = MIRAGES.parts.iter().filter(|p| p.species == "inverveil").collect();
        assert_eq!(selected.len(), 40);
        let face = selected.iter().find(|p| p.name == "two-level reflected spectral diamond").unwrap();
        assert!(face.positions.iter().zip(&face.pigments)
            .filter(|(v, w)| v[2] < 0. && v[1] < 79. && w[2] > 0.65).count() > 200,
            "original rear lower half is a dark optical diamond");
        assert!(face.positions.iter().filter(|v| v[2] > 14.5 && v[0].abs() < 15. && (70. ..86.).contains(&v[1])).count() > 20,
            "actual reflective facial surface reaches the existing animated glyphs");
        for (prefix, rings, expected, max_depth) in [
            ("long stepped reflected light plane", 21, 6, 6.0_f32),
            ("dark underside of reflected plane", 19, 6, 4.2),
            ("lower current arm", 21, 2, 6.0),
            ("lower curled current wrist", 21, 2, 4.0),
        ] {
            let sheets: Vec<_> = selected.iter().filter(|p| p.name.starts_with(prefix)).collect();
            assert_eq!(sheets.len(), expected);
            for sheet in sheets {
                let mut depths: Vec<f32> = sheet.positions[1..sheet.positions.len()-1].chunks_exact(rings)
                    .map(|ring| ring.iter().map(|v| v[2]).fold(f32::NEG_INFINITY, f32::max)
                        - ring.iter().map(|v| v[2]).fold(f32::INFINITY, f32::min)).collect();
                depths.sort_by(f32::total_cmp);
                assert!(depths[depths.len()/2] < max_depth, "{} must read as a thin optical sheet", sheet.name);
            }
        }
    }

    #[test]
    fn cidermaw_original_distinct_raised_foaming_cheeks() {
        let selected: Vec<_> = APPLES.parts.iter().filter(|p| p.species == "cidermaw").collect();
        let cheeks: Vec<_> = selected.iter().filter(|p| p.name == "inflated fermentation pressure cheek").collect();
        assert_eq!(cheeks.len(), 2);
        for cheek in cheeks {
            let hot = cheek.positions.iter().zip(&cheek.pigments);
            assert!(hot.clone().filter(|(v, w)| v[2] > 20. && w[0] > 0.35).count() > 25,
                    "white pressure-cell relief is visible on the authentic front");
            assert!(hot.clone().filter(|(v, w)| v[2] > 27. && w[0] > 0.35 && w[1] > 0.15).count() > 10,
                    "pale rims retain the original pink cider flesh");
            assert!(cheek.positions.iter().any(|v| v[2] > 35.),
                    "actual continuous raised bubble contours, not painted dots");
        }
        let blades: Vec<_> = selected.iter().filter(|p| p.name == "veined curved apple leaf blade"
            && matches!(p.joint.as_str(), "left" | "right")).collect();
        assert_eq!(blades.len(), 2);
        for blade in blades {
            let tip = blade.positions.last().unwrap();
            assert!((tip[0].abs() - 53.).abs() < 0.00001 && (tip[1]-29.).abs() < 0.00001
                && (tip[2]-27.).abs() < 0.00001, "real outward and upturned blade tip");
            assert!(blade.positions.iter().any(|p| p[2] > 31. && p[0].abs() > 36.),
                    "leaf blade wraps visibly forward beside pressure cheek");
        }
        let foam: Vec<_> = selected.iter().filter(|p| p.name == "small connected fermentation foam curl").collect();
        assert_eq!(foam.len(), 4);
        for curl in foam {
            assert!(curl.pigments.iter().filter(|w| w[0] > 0.5).count() > 75);
        }
    }

    #[test]
    fn kensigard_keeps_incision_and_native_articulations() {
        let selected = KENSIGARD.parts.iter().filter(|p| p.species == "kensigard").collect::<Vec<_>>();
        assert_eq!(selected.len(), 10);
        assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), 13082);
        assert_eq!(selected.iter().filter(|p| p.name.contains("incised fictional rune")).count(), 1);
        assert_eq!(selected.iter().filter(|p| p.name.contains("incised branching fracture")).count(), 1);
        for owner in ["head", "body", "left", "right", "foot_left", "foot_right"] {
            assert!(selected.iter().any(|p| p.joint == owner));
        }
    }
    #[test]
    fn kensigard_has_four_distinct_incisures_a_stone_nose_and_separate_diagonal_fractures() {
        let front=KENSIGARD.parts.iter().find(|p|p.name.contains("incised fictional rune")).unwrap();
        let dark=|p:&[f32;3], w:&[f32;3]|p[2]>15. && 1.-w.iter().sum::<f32>()>0.65;
        let face=front.positions.iter().zip(&front.pigments);
        assert!(face.clone().filter(|(p,w)|dark(p,w) && p[0].abs()<8. && (20. ..51.).contains(&p[1])).count()>40);
        assert!(face.clone().filter(|(p,w)|dark(p,w) && p[0].abs()<8. && (55. ..64.).contains(&p[1])).count()>15);
        for side in [-1.,1.] {
            assert!(face.clone().filter(|(p,w)|dark(p,w) && p[0]*side>13. && (30. ..51.).contains(&p[1])).count()>15,
                "detached lateral fictional runes on each side of the central diamond");
        }
        assert!(face.clone().filter(|(p,w)|dark(p,w) && p[2]<26. && (20. ..64.).contains(&p[1])).count()>95,
            "native dark symbols must be carved into the actual stone");
        assert!(face.filter(|(p,w)|p[0].abs()<4. && (66. ..79.).contains(&p[1]) && p[2]>20. && w[1]>0.7).count()>20,
            "stone nose must remain between both eye sockets");
        let rear=KENSIGARD.parts.iter().find(|p|p.name.contains("incised branching fracture")).unwrap();
        for (lo,hi) in [(58.,86.),(31.,55.)] {
            assert!(rear.positions.iter().zip(&rear.pigments).filter(|(p,w)|p[1]>lo && p[1]<hi
                && p[2] < -12. && 1.-w.iter().sum::<f32>()>0.6).count()>14);
        }
        let mut m=Model::new([[255;3],[197,173,132],[74,82,115],[0;3]],Gaze::for_species("kensigard"));
        assert!(super::super::foundry::sculpt(&mut m,"kensigard"));
        assert!(!m.parts.iter().any(|p|p.name.contains("bezel")),"stone guardian has no glass visor");
        assert_eq!(m.eyes.len(),1);
        assert_eq!(m.eyes[0].height,72.);
        assert_eq!(m.eyes[0].radius,4.);
        let (lo,hi)=crate::species_rig::point_bounds(m.mesh.positions.iter().copied().map(Vec3::from_array));
        assert!(lo.abs_diff_eq(Vec3::new(-48.93374,1.,-28.),0.00001));
        assert!(hi.abs_diff_eq(Vec3::new(48.93374,96.08814,37.),0.00001));
        m.finish();
        assert!(m.neck.abs_diff_eq(Vec3::new(-5.9604645e-8,0.49464905,0.07046347),0.000001));
    }

    #[test]
    fn peat_clinkers_keep_fractured_magma_layers_and_elemental_progression() {
        for (name, count, verts, layers) in [("emberm", 14, 9086, 1), ("smoulden", 19, 14586, 2), ("cinderfen", 17, 16290, 3)] {
            let selected = PEAT_CLINKERS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name == "fractured peat clinker slab with recessed magma seam").count(), layers);
            assert_eq!(selected.iter().filter(|p| p.name == "swept ember flame with hot core").count(), 2);
            assert_eq!(selected.iter().filter(|p| p.name == "floating cinder spiral with hot helical fractures").count(), if layers == 3 { 1 } else { 0 });
            assert_eq!(selected.iter().filter(|p| p.name == "molten fissure through articulated coal fist").count(), if layers > 1 { 2 } else { 0 });
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn berry_muffins_preserve_calyx_and_real_crimped_crust() {
        for (name, count, verts) in [("berryboo", 12, 9372), ("muffiend", 17, 10520)] {
            let selected = BERRY_MUFFINS.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| p.name == "five-lobed wrist berry calyx").count(), 2);
            assert_eq!(selected.iter().filter(|p| p.name == "five-point folded blueberry crown sepal").count(), if name == "berryboo" { 5 } else { 0 });
            assert_eq!(selected.iter().filter(|p| p.name == "sixteen crimped baking-paper pleats").count(), if name == "muffiend" { 1 } else { 0 });
            for owner in ["head", "body", "left", "right", "tip_left", "tip_right", "crest"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn muffiend_jagged_crust_and_five_fangs_are_physically_rooted() {
        let parts:Vec<_>=BERRY_MUFFINS.parts.iter().filter(|p|p.species=="muffiend").collect();
        let crust=parts.iter().find(|p|p.name=="deeply split uneven baked muffin crust").unwrap();
        let inside=|v:[f32;3]| {
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();
            let mut hit=0;
            for t in crust.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(crust.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue;}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5 {hit+=1;}
            }
            hit%2==1
        };
        let teeth:Vec<_>=parts.iter().filter(|p|p.name=="ivory jagged tooth").collect();
        assert_eq!(teeth.len(),5);
        for tooth in teeth {
            assert!(tooth.positions.iter().filter(|&&v|inside(v)).count()>25);
            assert!(tooth.positions.iter().any(|v|v[2]>37.4));
        }
        assert!(crust.pigments.iter().filter(|w|w[2]>0.35).count()>20);
        assert!(crust.pigments.iter().filter(|w|w[2]>0.27).count()>200);
        let mut m=Model::new([[255;3],[222,165,98],[58,49,115],[0;3]],Gaze::for_species("muffiend"));
        assert!(super::super::festival::sculpt(&mut m,"muffiend"));
        assert_eq!(m.hinges[crate::regional_species::JAW],Some(Vec3::new(0.,58.,28.)));
        let mouth:Vec<_>=m.mesh.positions.iter().zip(&m.owners).filter(|(_,o)|**o==crate::regional_species::JAW).map(|(p,_)|p).collect();
        let xlo=mouth.iter().map(|p|p[0]).fold(f32::INFINITY,f32::min);
        let xhi=mouth.iter().map(|p|p[0]).fold(f32::NEG_INFINITY,f32::max);
        assert!(xhi-xlo>50.);
        m.finish();
    }

    #[test]
    fn griddle_cakes_preserve_toasted_single_disc_and_three_layer_syrup_stack() {
        for (name, count, verts, layers) in [("flapip", 10, 6528, 1), ("stackajack", 16, 13266, 3)] {
            let selected = GRIDDLE_CAKES.parts.iter().filter(|p| p.species == name).collect::<Vec<_>>();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.iter().map(|p| p.positions.len()).sum::<usize>(), verts);
            assert_eq!(selected.iter().filter(|p| matches!(p.name.as_str(), "vertical toasted griddle cake disc" | "fluffy horizontal griddle cake layer")).count(), layers);
            assert_eq!(selected.iter().filter(|p| p.name == "softened bevelled butter pat" && p.joint == "crest").count(), 1);
            assert_eq!(selected.iter().filter(|p| p.name == "rounded hanging maple syrup wrist curl").count(), 2);
            for owner in ["head", "foot_left", "foot_right", "left", "right", "tip_left", "tip_right", "crest"] {
                assert!(selected.iter().any(|p| p.joint == owner));
            }
            assert!(selected.iter().flat_map(|p| &p.pigments).all(|w| w.iter().all(|v|(0.0..=1.).contains(v)) && w.iter().sum::<f32>() <= 1.00001));
        }
    }
    #[test]
    fn flapip_is_a_glazed_griddle_cake_with_real_folded_toasted_wrist_flaps() {
        let parts=GRIDDLE_CAKES.parts.iter().filter(|p|p.species=="flapip").collect::<Vec<_>>();
        assert_eq!(parts.len(),10);
        let cake=parts.iter().find(|p|p.name=="vertical toasted griddle cake disc").unwrap();
        assert!(cake.positions.iter().zip(&cake.pigments).filter(|(p,w)|p[2]>0. && p[1]>54. && w[2]>0.8).count()>160);
        assert!(cake.positions.iter().zip(&cake.pigments).filter(|(p,w)|p[2]>0. && p[1]<49. && w[1]>0.8).count()>80);
        // Compare the authored front relief to its actual original disc
        // ring z=29*t-12; the dark glaze must stand raised in geometry.
        let raised=cake.positions.iter().zip(&cake.pigments).enumerate().skip(1)
            .take(cake.positions.len()-2).filter(|(i,(p,w))|{
                let t=(1+(i-1)/48) as f32/32.;
                p[2]>29.*t-12.+0.15 && w[2]>0.8
            }).count();
        assert!(raised>140);
        for owner in ["tip_left","tip_right"] {
            let flap=parts.iter().find(|p|p.joint==owner).unwrap();
            assert_eq!(flap.name,"rounded hanging maple syrup wrist curl");
            assert!(flap.positions.iter().all(|p|p[1]>=29. && p[1]<=50.));
            assert!(flap.pigments.iter().filter(|w|w[2]>0.8).count()>250);
            assert!(flap.pigments.iter().filter(|w|w[1]>0.8).count()>250);
        }
        let mut m=Model::new([[255;3],[247,197,82],[140,82,41],[0;3]],Gaze::for_species("flapip"));
        assert!(super::super::festival::sculpt(&mut m,"flapip"));
        assert_eq!(m.eyes.len(),1);
        assert_eq!(m.eyes[0].height,52.);
        assert_eq!(m.eyes[0].radius,6.);
        let sclera=m.owners.iter().zip(&m.mesh.colors)
            .filter(|(j,w)|**j==crate::regional_species::EYES && w[0]>0.9).count();
        assert!(sclera>=124,"paired actual white sclera under the existing animated pupil");
        let white_front=m.owners.iter().zip(&m.mesh.positions).zip(&m.mesh.colors)
            .filter(|((j,_),w)|**j==crate::regional_species::EYES && w[0]>0.9)
            .map(|((_,p),_)|p[2]).fold(f32::NEG_INFINITY,f32::max);
        let pupil_front=m.owners.iter().zip(&m.mesh.positions)
            .filter(|(j,_)|**j==crate::regional_species::EYES+1)
            .map(|(_,p)|p[2]).fold(f32::NEG_INFINITY,f32::max);
        assert!(pupil_front>white_front+1.,"white underlay must never occlude the native black pupil");
        m.finish();
        assert!(m.neck.abs_diff_eq(Vec3::new(0.0073462874,0.4545381,-0.07041298),0.000001));
    }

    #[test]
    fn stackajack_three_layers_have_joined_maple_streams_and_golden_mitts() {
        let parts:Vec<_>=GRIDDLE_CAKES.parts.iter().filter(|p|p.species=="stackajack").collect();
        let layers:Vec<_>=parts.iter().filter(|p|p.name=="fluffy horizontal griddle cake layer").collect();
        assert_eq!(layers.len(),3);
        for (index,layer) in layers.iter().enumerate() {
            let limits=[(36..=43,39..=47),(51..=59,75..=83),(53..=61,38..=46)];
            let (rear,front)=limits[index].clone();
            for (side,range) in [(-1.,rear),(1.,front)] {
                let sample:Vec<_>=layer.positions.iter().zip(&layer.pigments).filter(|(p,_)|side*p[2]>20. && p[0].abs()<30.).collect();
                let dark=sample.iter().filter(|(_,w)|w[2]>w[1]&&w[2]>0.60).count()*100/sample.len();
                assert!(range.contains(&dark),"actual native maple concentration follows layer and face");
            }
        }
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        let beard=parts.iter().find(|p|p.name=="flowing maple syrup beard").unwrap();
        let cap=parts.iter().find(|p|p.name=="flowing scalloped maple syrup crown cap").unwrap();
        assert_eq!(beard.joint,"head");
        for (layer,min_contact) in layers.iter().zip([25,45,70]) {
            assert!(beard.positions.iter().filter(|&&p|inside(layer,p)).count()>=min_contact,
                "actual front syrup sheet flows across each native griddle layer");
        }
        assert!(beard.positions.iter().filter(|&&p|inside(cap,p)).count()>=20,"no detached syrup beard: the actual crown owns its source");
        for joint in ["left","right"] {
            let arm=parts.iter().find(|p|p.joint==joint).unwrap();
            let tip=format!("tip_{joint}");let mitt=parts.iter().find(|p|p.joint==tip).unwrap();
            let gold=mitt.pigments.iter().filter(|w|w[1]>w[2]).count()*100/mitt.pigments.len();
            assert!((55..=62).contains(&gold));
            assert!(mitt.positions.iter().filter(|&&p|inside(arm,p)).count()>=100,"golden pancake mitt remains actually seated on the carried native wrist");
        }
        let (lo,hi)=crate::species_rig::point_bounds(parts.iter().flat_map(|p|p.positions.iter().copied()).map(Vec3::from_array));
        assert!(lo.abs_diff_eq(Vec3::new(-62.7039,1.,-40.88219),0.00001));
        assert!(hi.abs_diff_eq(Vec3::new(62.7039,85.9999,43.86992),0.00001));
        let mut m=Model::new([[255;3],[255,158,66],[140,82,41],[0;3]],Gaze::for_species("stackajack"));
        assert!(super::super::festival::sculpt(&mut m,"stackajack"));
        assert_eq!(m.mesh.positions.len(),14462);
        assert_eq!(m.eyes.len(),1);assert_eq!(m.eyes[0].height,69.);assert_eq!(m.eyes[0].radius,6.);
        m.finish();assert!(m.neck.abs_diff_eq(Vec3::new(0.00026470423,0.5452781,-0.09970847),0.000001));
    }

    #[test]
    fn rimepelt_ember_tufts_attach_to_ears_and_the_ruff_wraps_the_real_pelt() {
        let parts = EVOLUTIONS.parts.iter().filter(|p| p.species == "rimepelt").collect::<Vec<_>>();
        assert_eq!(parts.len(),8);
        for (side, owner) in [(-1., "crest"),(1., "crest_right")] {
            let ear = parts.iter().find(|p| p.joint == owner && p.name == "mature dark ear").unwrap();
            let flame = parts.iter().find(|p| p.joint == owner && p.name == "plumed ember tuft").unwrap();
            assert_eq!(flame.positions[0],[side*24.,86.,34.]);
            assert_eq!(*flame.positions.last().unwrap(),[side*40.59626,116.,8.]);
            let distance = ear.positions.iter().flat_map(|a| flame.positions.iter()
                .map(move |b| Vec3::from_array(*a).distance_squared(Vec3::from_array(*b))))
                .fold(f32::INFINITY,f32::min);
            assert!(distance < 1., "ember flames must actually contact the matching animated dark ear");
        }
        let ruffs = parts.iter().filter(|p| p.name == "flowing ember shoulder mantle").collect::<Vec<_>>();
        assert_eq!(ruffs.len(),2);
        for r in ruffs {
            assert_eq!(r.joint,"body");
            assert!(r.positions.iter().zip(&r.pigments).filter(|(p,w)| p[1]>72.66 && w[1]>0.8).count()>250,
                "orange ruff must clear the real pelt upper envelope, not sink into it");
            assert!(r.positions.iter().zip(&r.pigments).filter(|(p,w)| p[2] < -20. && p[1]>58. && w[1]>0.8).count()>350,
                "swept ember ruff must read from behind as well");
            assert!(r.positions.iter().filter(|p| p[0].abs()<4. && p[1]>64. && p[2]<0.).count()>220,
                "both cape halves must reach the central dorsal seam");
        }
        let (lo,hi) = crate::species_rig::point_bounds(parts.iter().flat_map(|p| p.positions.iter().copied()).map(Vec3::from_array));
        assert!(lo.abs_diff_eq(Vec3::new(-40.59626,22.24027,-60.),0.00001));
        assert!(hi.abs_diff_eq(Vec3::new(40.59626,116.,43.),0.00001));
    }

    #[test]
    fn borealynx_frost_cape_covers_pelt_and_ember_ruff_wraps_native_shoulders() {
        let find = |name| EVOLUTIONS.parts.iter().find(|p|
            p.species == "borealynx" && p.name == name).unwrap();
        let pelt = find("coherent mature lynx pelt");
        let cape = find("contiguous frost mantle");
        let ruff = find("continuous dorsal ember neck ruff");
        let top = |part: &Part| part.positions.iter().map(|p| p[1]).fold(0., f32::max);
        assert!(top(cape) > top(pelt) + 2., "frost cape must cover the real haunch");
        assert!(top(ruff) > top(cape), "orange shoulder crest must show at the rear");
        assert_eq!(cape.joint, "body");
        assert_eq!(ruff.joint, "body");
        // White crown and cyan sculpted hem both remain broad enough to
        // read at native camera scale without brightening the dark pelt.
        let outer = cape.positions.iter().zip(&cape.pigments).filter(|(p,_)| p[0].abs()>30.);
        assert!(outer.clone().any(|(_, w)| w[0] > 0.8));
        assert!(outer.clone().any(|(_, w)| w[2] > 0.8));
        assert!(ruff.positions.iter().zip(&ruff.pigments).any(|(p,w)| p[2] < 0. && p[1] > 65. && w[1] > 0.8));
        assert!(ruff.positions.iter().any(|p| p[0] > 30.));
        assert!(ruff.positions.iter().any(|p| p[0] < -30.));
    }

    #[test]
    fn reverloon_broad_transported_echo_wings_and_white_neck_keep_native_art() {
        let parts: Vec<_> = LOOBIT_FAMILY.parts.iter().filter(|p| p.species == "reverloon").collect();
        assert_eq!(parts.len(), 18);
        assert_eq!(parts.iter().map(|p| p.positions.len()).sum::<usize>(), 14720);
        let neck = parts.iter().find(|p| p.name == "curved neck").unwrap();
        assert!(neck.pigments.iter().filter(|w| w[0] > 0.62).count() > 100);
        assert_eq!(parts.iter().filter(|p| p.name == "primary feather").count(), 6);
        for owner in ["tip_left", "tip_right"] {
            let wave = parts.iter().find(|p| p.name == "spectral wave lobe" && p.joint == owner).unwrap();
            assert!(wave.pigments.iter().filter(|w| w[1] > 0.6).count() > 400);
            let extent = |axis: usize| {
                let lo = wave.positions.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min);
                let hi = wave.positions.iter().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max);
                hi - lo
            };
            assert!(extent(1) > 50. && extent(2) > 33., "echo must be a broad curled volume");
        }
        let scapular: Vec<_> = parts.iter().filter(|p| p.name == "scapular feathers").collect();
        assert_eq!(scapular.len(), 2);
        assert!(scapular.iter().all(|p| p.pigments.iter().filter(|w| w[1] > 0.6).count() > 300));
    }

    #[test]
    fn goalossus_grown_ice_guard_has_two_angular_faces_and_dark_mask_vents() {
        let parts: Vec<_> = HOCKEY_ICE.parts.iter().filter(|p| p.species == "goalossus").collect();
        assert_eq!(parts.len(), 59);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(), 16450);
        let yoke = parts.iter().find(|p|p.name=="broad white sculpted yoke armor").unwrap();
        let mask = parts.iter().find(|p|p.name=="sculpted tapered native living ice helmet").unwrap();
        let rear_ice = |p: &[f32;3]| p[2] < -13.;
        assert!(yoke.positions.iter().any(|p|rear_ice(p)&&p[1]<36.),
            "triangular rear ice plate extends to its point, not a collar");
        assert!(yoke.positions.iter().zip(&yoke.pigments).filter(|(p,w)|rear_ice(p)&&w[0]>0.7).count()>50);
        assert!(yoke.positions.iter().zip(&yoke.pigments).filter(|(p,w)|rear_ice(p)&&w[2]>0.7).count()>10);
        assert!(mask.positions.iter().zip(&mask.pigments).filter(|(p,w)|p[2]<0.&&w[2]>0.65).count()>45);
        assert!(mask.positions.iter().zip(&mask.pigments).filter(|(p,w)|p[2]<0.&&w[0]>0.55).count()>15);
        let shoulders: Vec<_> = parts.iter().filter(|p|p.name=="contoured living ice shoulder pad").collect();
        assert_eq!(shoulders.len(),2);
        for pad in shoulders {
            assert!(pad.pigments.iter().filter(|w|w[2]>0.7).count()>280);
            assert!(pad.pigments.iter().filter(|w|w[1]>0.7).count()>120);
        }
    }

    #[test]
    fn waywolf_forked_trail_pelt_is_contiguous_and_bushy_tail_stays_level() {
        let parts: Vec<_> = WOLVES.parts.iter().filter(|p|p.species=="waywolf").collect();
        assert_eq!(parts.len(),23);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),16202);
        let torso=parts.iter().find(|p|p.name=="athletic torso").unwrap();
        let neck=parts.iter().find(|p|p.name=="broad chest and neck").unwrap();
        for side in [-1.,1.] {
            assert!(torso.positions.iter().zip(&torso.pigments)
                .filter(|(p,w)|p[0]*side>12.&&p[1]>48.&&p[2]>5.&&w[0]>0.7).count()>35);
        }
        let pelt: Vec<_> = parts.iter().filter(|p|p.name=="swept directional mane").collect();
        assert_eq!(pelt.len(),6);
        for lock in pelt {
            assert_eq!(lock.joint,"body");
            assert!(lock.positions.iter().all(|p|p[1]<88.),"natural low pelt, not erect toy spikes");
            assert!(lock.pigments.iter().filter(|w|w[1]>0.7).count()>100);
            let near=lock.positions.iter().filter(|a|
                torso.positions.iter().chain(&neck.positions).any(|b|
                    Vec3::from_array(**a).distance_squared(Vec3::from_array(*b))<9.))
                .count();
            assert!(near>=50,"fur lock must overlap its native torso or neck");
        }
        let brush=parts.iter().find(|p|p.name=="white tipped sweeping tail").unwrap();
        assert_eq!(brush.joint,"brush");
        assert!(brush.positions.iter().all(|p|p[1]<90.));
        assert!(brush.positions.iter().any(|p|p[2]< -105.));
        assert!(brush.pigments.iter().filter(|w|w[0]>0.7).count()>200);
    }

    #[test]
    fn waywolf_mature_level_plume_and_grounded_hocks_keep_native_owners() {
        let parts: Vec<_> = WOLVES.parts.iter().filter(|p|p.species=="waywolf").collect();
        let brush=parts.iter().find(|p|p.name=="white tipped sweeping tail").unwrap();
        let span=|p:&Part,axis:usize| {
            p.positions.iter().map(|v|v[axis]).fold(f32::NEG_INFINITY,f32::max)
                -p.positions.iter().map(|v|v[axis]).fold(f32::INFINITY,f32::min)
        };
        assert!(span(brush,1)<25. && span(brush,0)>38. && span(brush,2)>75.);
        assert_eq!(brush.positions[0],[0.,53.,-29.]);
        assert!(brush.positions.last().unwrap()[2]< -105.);
        for side in ["left","right"] {
            let hock=parts.iter().find(|p|p.joint==format!("hind_{side}")&&p.name=="hind hock").unwrap();
            let paw=parts.iter().find(|p|p.joint==hock.joint&&p.name=="shaped three-toe paw").unwrap();
            assert!(hock.positions.iter().any(|p|p[2]< -43.));
            let near=hock.positions.iter().filter(|a|paw.positions.iter().any(|b|
                Vec3::from_array(**a).distance_squared(Vec3::from_array(*b))<1.5)).count();
            assert!(near>8,"the distal hock must actually meet its own planted paw");
        }
        let mut m=Model::new([[255;3],[89,222,255],[90,33,198],[0;3]],Gaze::for_species("waywolf"));
        assert!(super::super::mammals::sculpt(&mut m,"waywolf"));
        m.finish();
        let eyes:Vec<_>=m.mesh.positions.iter().zip(&m.owners).filter(|(_,o)|**o>=17).map(|(p,_)|p).collect();
        let max_y=eyes.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max);
        let min_y=eyes.iter().map(|p|p[1]).fold(f32::INFINITY,f32::min);
        assert!(max_y-min_y<0.115);
        assert!(eyes.iter().all(|p|p[2]<0.72));
    }

    #[test]
    fn talursa_dorsal_angular_slabs_are_distinct_from_its_exposed_flank_columns() {
        let p: Vec<_> = BEARS.parts.iter().filter(|p| p.species == "talursa").collect();
        let span = |part: &Part, axis: usize| {
            part.positions.iter().map(|v| v[axis]).fold(f32::NEG_INFINITY, f32::max)
                - part.positions.iter().map(|v| v[axis]).fold(f32::INFINITY, f32::min)
        };
        let slabs: Vec<_> = p.iter().filter(|p| p.name == "adult broad angular dorsal basalt slab").collect();
        let columns: Vec<_> = p.iter().filter(|p| p.name == "adult exposed broken basalt flank column").collect();
        assert_eq!(slabs.len(), 5);
        assert_eq!(columns.len(), 6);
        assert!(slabs.iter().filter(|p| span(p, 0) > 35.).count() == 4);
        assert!(columns.iter().all(|p| span(p, 1) > 30. && span(p, 1) > 1.5*span(p, 0)));
        assert!(slabs.iter().chain(columns.iter()).all(|p| p.joint == "body"));
        assert!(p.iter().map(|p| p.positions.len()).sum::<usize>() < 16_500);
        assert_eq!(BEARS.parts.iter().filter(|p| p.species == "cubluff" && p.name == "basalt cliff growth").count(), 3);
    }

    #[test]
    fn kindlit_rear_saddle_and_rooted_broad_ember_ears() {
        let parts:Vec<_>=ART.parts.iter().filter(|p|p.species=="kindlit").collect();
        let body=parts.iter().find(|p|p.name=="sculpted lynx pelt").unwrap();
        let skull=parts.iter().find(|p|p.name=="continuous masked lynx skull").unwrap();
        // Central rear/dorsal area previously had zero solid ash
        // vertices. The original packed back shows a connected saddle.
        assert!(body.positions.iter().zip(&body.pigments).filter(|(v,w)|
            w[2]>0.9 && v[1]>46. && v[2]> -29. && v[2]< -8. && v[0].abs()<14.).count()>150);
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        for owner in ["crest","crest_right"] {
            let ear=parts.iter().find(|p|p.name=="sculpted dark ear"&&p.joint==owner).unwrap();
            let tuft=parts.iter().find(|p|p.name=="swept ember tuft"&&p.joint==owner).unwrap();
            let depth=tuft.positions.iter().map(|v|v[2]).fold(f32::NEG_INFINITY,f32::max)
                -tuft.positions.iter().map(|v|v[2]).fold(f32::INFINITY,f32::min);
            assert!(depth>23.);
            assert!(ear.positions.iter().filter(|&&v|inside(skull,v)).count()>90);
            assert!(tuft.positions.iter().filter(|&&v|inside(ear,v)).count()>12);
        }
    }

    #[test]
    fn kindlit_authored_pelt_mask_and_snowshoe_parts_are_not_detached_spot_primitives() {
        let parts: Vec<_> = ART.parts.iter().filter(|p| p.species == "kindlit").collect();
        let pelt = parts.iter().find(|p| p.name == "sculpted lynx pelt").unwrap();
        assert!(pelt.pigments.iter().filter(|w| w[2] > 0.9).count() * 100 / pelt.pigments.len() >= 18,
            "pelt ash bands must have real dark interior, not smeared mixed vertices");
        let skull = parts.iter().find(|p| p.name == "continuous masked lynx skull").unwrap();
        assert_eq!(skull.joint, "head");
        assert!(skull.pigments.iter().filter(|w| w[0] > 0.7).count() > 150);
        for joint in ["foot_left", "foot_right", "hind_left", "hind_right"] {
            let leg = parts.iter().find(|p| p.name == format!("continuous snowshoe {joint}")).unwrap();
            assert_eq!(leg.joint, joint);
            assert!(leg.positions.iter().any(|p| p[1] == 0.));
            assert!(leg.pigments.iter().filter(|p| p[2] > 0.65).count() * 100 / leg.pigments.len() > 15);
        }
    }




    #[test]
    fn dewdant_original_gold_drop_articulated_six_legs_and_antennae() {
        let parts:Vec<_>=ANTS.parts.iter().filter(|p|p.species=="dewdant").collect();
        assert_eq!(parts.len(),36);
        let get=|name:&str|*parts.iter().find(|p|p.name==name).unwrap();
        let body=get("tapered thoracic shell");let head=get("faceted rounded cranium");
        let waist=get("waist petiole");let abdomen=get("continuous glossy honey reservoir");
        let jaw=get("lower lip chitin");
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        assert!(abdomen.positions.iter().map(|v|v[0]).fold(0.,f32::max)>23.);
        assert!(abdomen.pigments.iter().filter(|w|w[1]>0.65).count()>500);
        assert!(abdomen.pigments.iter().filter(|w|w[2]>0.65).count()>450);
        assert!(abdomen.positions.iter().filter(|&&v|inside(waist,v)||inside(body,v)).count()>115);
        for side in ["left","right"] {
            let feeler=get(&format!("bent sensory feeler {side}"));
            let club=get(&format!("amber antenna sensory club {side}"));
            let mandible=get(&format!("curved honey scoop mandible {side}"));
            assert!(feeler.positions.iter().filter(|&&v|inside(head,v)).count()>90);
            assert!(feeler.positions.iter().filter(|&&v|inside(club,v)).count()>100);
            assert!(mandible.positions.iter().filter(|&&v|inside(head,v)||inside(jaw,v)).count()>105);
            for role in ["hind","middle","fore"] {
                let leg=get(&format!("{role} jointed chitin leg {side}"));
                let toe=get(&format!("{role} gripping tarsus {side}"));
                assert!(leg.positions.iter().filter(|&&v|inside(body,v)).count()>55);
                assert!(leg.positions.iter().filter(|&&v|inside(toe,v)).count()>65);
                assert!(toe.pigments.iter().filter(|w|w[1]>0.65).count()>45);
                assert_eq!(toe.positions.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min),0.);
            }
        }
        let points=parts.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let(lo,hi)=crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-34.999999,0.,-63.999999),0.00001));
        assert!(hi.abs_diff_eq(Vec3::new(34.999999,75.999999,60.724968),0.00001));
    }

    #[test]
    fn pipulse_asymmetric_ivory_crest_and_real_blue_gold_counterweight() {
        let parts:Vec<_>=RHYTHM.parts.iter().filter(|p|p.species=="pipulse").collect();
        assert_eq!(parts.len(),15);
        let get=|name:&str|*parts.iter().find(|p|p.name==name).unwrap();
        let body=get("rounded pulse torso");let head=get("sculpted rhythm skull");
        let crest=get("sweeping rhythm crest");let ear=get("short opposite counter-ear");
        let tail=get("curved beat-tail stem");let weight=get("beat counterweight");
        let span=|p:&Part,j:usize|p.positions.iter().map(|v|v[j]).fold(f32::NEG_INFINITY,f32::max)
            -p.positions.iter().map(|v|v[j]).fold(f32::INFINITY,f32::min);
        let count=|p:&Part,j:usize|p.pigments.iter().filter(|w|w[j]>0.5).count();
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        assert!(count(head,0)>150&&count(head,1)>90&&count(head,2)>500);
        assert!(count(body,1)>140&&count(body,0)>280);
        assert!(count(crest,0)>320&&count(crest,1)>350&&span(crest,1)>1.5*span(crest,2));
        assert!(count(ear,2)>290&&count(ear,1)>150);
        assert!(span(weight,2)<0.5*span(weight,0)&&count(weight,1)>300&&count(weight,2)>300);
        assert!(crest.positions.iter().filter(|&&v|inside(head,v)).count()>70);
        assert!(ear.positions.iter().filter(|&&v|inside(head,v)).count()>75);
        assert!(tail.positions.iter().filter(|&&v|inside(body,v)).count()>80);
        assert!(tail.positions.iter().filter(|&&v|inside(weight,v)).count()>90);
        let points=parts.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let(lo,hi)=crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-34.,0.04375,-40.),0.00001));
        assert!(hi.abs_diff_eq(Vec3::new(34.,96.38275,30.),0.00001));
    }

    #[test]
    fn pailbaron_has_ink_brim_broad_grin_and_two_rooted_cookie_discs() {
        let parts:Vec<_>=COOKIES.parts.iter().filter(|p|p.species=="pailbaron").collect();
        assert_eq!(parts.len(),72);
        let get=|name:&str|*parts.iter().find(|p|p.name==name).unwrap();
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        let face=get("folded paper face mask");
        let pail=get("actual folded open cookie pail with rolled rim");
        let grin=get("articulated pail open grin");
        assert!(grin.positions.iter().map(|v|v[0]).fold(0.,f32::max)>9.);
        assert!(grin.positions.iter().filter(|&&v|inside(face,v)||inside(pail,v)).count()>45);
        assert!(face.pigments.iter().filter(|w|w.iter().sum::<f32>()<0.3).count()>10);
        for side in ["left","right"] {
            let palm=get(&format!("articulated baked cookie palm {side}"));
            let arm=get(&format!("small cookie carrying arm {side}"));
            assert!(palm.positions.iter().filter(|&&v|inside(arm,v)).count()>55);
            assert!(palm.positions.iter().filter(|p|p[2]>23.).count()>150);
            assert!(palm.pigments.iter().filter(|w|w[2]>0.8).count()>50);
        }
        let points=parts.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let (lo,hi)=crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-46.399605,0.,-40.32),0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(46.588629,111.936569,42.550001),0.0001));
    }

    #[test]
    fn casserogre_crown_and_side_crust_form_connected_broad_masses() {
        let p:Vec<_>=HOTDISH.parts.iter().filter(|p|p.species=="casserogre").collect();
        let get=|name:&str|*p.iter().find(|p|p.name==name).unwrap();
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        let body=get("coarse irregular baked potato crust body");
        let head=get("molten casserole ogre head");
        for i in 0..3 {
            let l=get(&format!("baked tater tot crown/back ridge left{i}"));
            let r=get(&format!("baked tater tot crown/back ridge right{i}"));
            for part in [l,r] {
                assert!(part.positions.iter().filter(|&&v|inside(head,v)||inside(body,v)).count()>145);
            }
            if i<2 {
                assert!(l.positions.iter().filter(|&&v|inside(r,v)).count()>60);
                assert!(r.positions.iter().filter(|&&v|inside(l,v)).count()>60);
            }
            for side in ["left","right"] {
                let root=get(&format!("irregular intact crisp potato ridge {side}{i}"));
                assert!(root.positions.iter().filter(|&&v|inside(head,v)||inside(body,v)).count()>155);
            }
        }
    }

    #[test]
    fn casserogre_broad_jagged_mouth_and_cooked_crust_arms() {
        let parts:Vec<_>=HOTDISH.parts.iter().filter(|p|p.species=="casserogre").collect();
        assert_eq!(parts.len(),45);
        let get=|name:&str|*parts.iter().find(|p|p.name==name).unwrap();
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        let head=get("molten casserole ogre head");
        let mouth=get("moving dark casserole ogre mouth");
        let body=get("coarse irregular baked potato crust body");
        assert!(mouth.positions.iter().map(|v|v[0]).fold(0.,f32::max)>19.9);
        assert!(mouth.positions.iter().filter(|&&v|inside(head,v)).count()>40);
        assert!(body.pigments.iter().filter(|w|w[2]>0.8).count()>100);
        for tooth in parts.iter().filter(|p|p.name.starts_with("pointed pale ogre tooth")) {
            assert!(tooth.positions.iter().filter(|&&v|inside(head,v)||inside(mouth,v)).count()>50);
        }
        for side in ["left","right"] {
            let arm=get(&format!("broad baked casserole arm {side}"));
            let fist=get(&format!("toasted articulated ogre knuckle {side}"));
            assert!(fist.positions.iter().filter(|&&v|inside(arm,v)).count()>120);
            assert!(arm.positions.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min)<17.);
        }
        let points=parts.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let (lo,hi)=crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-55.888492,0.,-39.428511),0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(56.190771,94.,44.921863),0.0001));
    }

    #[test]
    fn hissip_has_upturned_wide_spout_and_rooted_webbed_feet() {
        let selected:Vec<_>=SOFTSHELLS.parts.iter().filter(|p|p.species=="hissip").collect();
        assert_eq!(selected.len(),13);
        let get=|name:&str|*selected.iter().find(|p|p.name==name).unwrap();
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        let snout=get("living hollow snorkel snout");
        let skin=get("flexible facial skin");
        let lip:Vec<_>=snout.positions.iter().filter(|p|p[2]>55.).collect();
        let span=|j:usize|lip.iter().map(|p|p[j]).fold(f32::NEG_INFINITY,f32::max)
            -lip.iter().map(|p|p[j]).fold(f32::INFINITY,f32::min);
        assert!(span(0)>1.5*span(1));
        assert!(lip.iter().any(|p|p[1]>68.));
        assert!(snout.positions.iter().filter(|&&v|inside(skin,v)).count()>250);
        let shell=get("flexible leathery shell");
        assert!(shell.pigments.iter().filter(|w| w[1]>0.8).count()>850);
        for foot in ["foot_left","foot_right"] {
            let pad=selected.iter().find(|p|p.name=="opposed broad webbed foot"&&p.joint==foot).unwrap();
            let leg=selected.iter().find(|p|p.name=="leg root"&&p.joint==foot).unwrap();
            assert!(pad.positions.iter().filter(|&&v|inside(leg,v)).count()>170);
            assert!(pad.positions.iter().filter(|p|p[2]>25.).count()>140);
        }
        let points=selected.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let (lo,hi)=crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-45.60634,0.,-48.9),0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(45.60634,82.,58.),0.0001));
    }

    #[test]
    fn contrakett_actual_flat_snorkel_bright_carapace_and_four_rooted_webs() {
        let selected:Vec<_>=SOFTSHELLS.parts.iter().filter(|p|p.species=="contrakett").collect();
        assert_eq!(selected.len(),30);
        let get=|name:&str|*selected.iter().find(|p|p.name==name).unwrap();
        let span=|p:&Part,j:usize|p.positions.iter().map(|v|v[j]).fold(f32::NEG_INFINITY,f32::max)
            -p.positions.iter().map(|v|v[j]).fold(f32::INFINITY,f32::min);
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        let shell=get("flexible leathery shell");
        let rim=get("flexible rolling marginal rim");
        let skin=get("flexible facial skin");
        let snout=get("long flexible snorkel");
        assert!(span(snout,2)>2.5*span(snout,1));
        assert!(snout.positions.iter().filter(|&&v|inside(skin,v)).count()>155);
        assert!(shell.pigments.iter().filter(|w|w[1]>0.8).count()>500);
        assert!(shell.pigments.iter().filter(|w|w[2]>0.8).count()>400);
        for vent in selected.iter().filter(|p|p.name=="recessed shell-edge living vent") {
            assert!(vent.positions.iter().filter(|&&v|inside(shell,v)||inside(rim,v)).count()>350);
        }
        for foot in ["foot_left","foot_right","hind_left","hind_right"] {
            let paddle=selected.iter().find(|p|p.name=="broad three-web paddle"&&p.joint==foot).unwrap();
            let leg=selected.iter().find(|p|p.name=="muscular paddling limb"&&p.joint==foot).unwrap();
            // Previously the left two separate web pads had NO closed
            // parent-limb contact. Require genuine articulation roots.
            assert!(paddle.positions.iter().filter(|&&v|inside(leg,v)).count()>75);
            assert!((paddle.positions.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min)-2.57393).abs()<0.0001);
        }
        let points=selected.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let (lo,hi)=crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-61.95114,2.57393,-81.),0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(62.06922,63.46899,116.97119),0.0001));
    }

    #[test]
    fn all_three_native_starter_sculpts_keep_manifold_parts_palette_and_joint_identity() {
        for (name, expected) in [
            ("pouchid", 3),
            ("birchit", 5),
            ("kindlit", 11),
            ("slipperina", 4),
            ("cyprielle", 7),
            ("portabeau", 5),
            ("voyagear", 5),
            ("rimepelt", 8),
            ("borealynx", 12),
            ("loobit", 16),
            ("yodeloon", 16),
            ("reverloon", 18),
            ("wadebud", 20),
            ("rakehorn", 21),
            ("marshrack", 21),
            ("cubluff", 29),
            ("talursa", 37),
            ("trailpup", 19),
            ("pathfang", 21),
            ("waywolf", 23),
            ("kettlurk", 47),
            ("pipulse", 15),
            ("cadenset", 27),
            ("valorythm", 39),
            ("verdigrim", 20),
            ("pinit", 18),
            ("pitchwick", 13),
            ("pyropine", 22),
            ("scutlet", 22),
            ("barbelisk", 28),
            ("riceling", 20),
            ("reedraft", 31),
            ("zizalith", 40),
            ("zapsap", 20),
            ("tapacitor", 32),
            ("beetynamo", 38),
            ("hissip", 13),
            ("crosspout", 18),
            ("contrakett", 30),
            ("trollure", 33),
            ("crappeller", 40),
            ("wrigglet", 11),
            ("pupump", 25),
            ("mosquitan", 40),
            ("burrbud", 34),
            ("burroot", 44),
            ("dewdant", 36),
            ("barricant", 46),
            ("midgebit", 31),
            ("skeeterex", 39),
            ("owletch", 68),
            ("hollowl", 72),
            ("gloamowl", 82),
            ("flurrit", 41),
            ("hareskift", 49),
            ("clinklaw", 34),
            ("trapnack", 54),
            ("tactunnel", 25),
            ("driftpeg", 37),
            ("fencicle", 40),
            ("rimeguard", 44),
            ("burrowbill", 20),
            ("bankwing", 28),
            ("tussnip", 35),
            ("silksod", 46),
            ("dakotaskip", 56),
            ("vanechick", 38),
            ("silohawk", 48),
            ("rustlebee", 67),
            ("patchebee", 83),
            ("rivetqueen", 93),
            ("clickit", 37),
            ("windhopper", 43),
            ("skimnymph", 61),
            ("rimefoil", 61),
            ("vergloom", 64),
            ("loomlet", 17),
            ("inverveil", 40),
            ("sparkveil", 7),
            ("aurorill", 13),
            ("polarisma", 17),
            ("chislet", 26),
            ("buttermuse", 32),
            ("hatchit", 23),
            ("doublehex", 36),
            ("pipcorn", 20),
            ("pufflare", 24),
            ("popummel", 28),
            ("scraplow", 36),
            ("plowzer", 48),
            ("doughlin", 39),
            ("crumcone", 42),
            ("pailbaron", 72),
            ("sludgeski", 24),
            ("totlit", 27),
            ("casserogre", 45),
            ("bitterry", 58),
            ("pucklet", 10),
            ("skatuff", 35),
            ("goalossus", 59),
            ("snowpip", 21),
            ("squallfin", 25),
            ("whitewhirl", 25),
            ("nibbin", 11),
            ("cacheek", 20),
            ("furrowbank", 22),
            ("podlet", 8),
            ("flossail", 10),
            ("parafloss", 21),
            ("chorip", 15),
            ("choirbog", 16),
            ("bristub", 45),
            ("latchquill", 45),
            ("tapduck", 27),
            ("dartduck", 30),
            ("greytag", 32),
            ("mayquip", 29),
            ("hatchrush", 29),
            ("curdlet", 11),
            ("squeakurd", 13),
            ("pipboom", 34),
            ("boomruff", 36),
            ("prairondo", 40),
            ("bluestip", 23),
            ("stembolt", 29),
            ("prairion", 33),
            ("sodcalf", 24),
            ("rumblehide", 27),
            ("thundraze", 29),
            ("oatlet", 15),
            ("millimp", 16),
            ("flourgeist", 13),
            ("knotlet", 11),
            ("lasserp", 9),
            ("knotitan", 14),
            ("settkit", 23),
            ("braclaw", 27),
            ("riftmaul", 31),
            ("pendulop", 14),
            ("crispip", 16),
            ("cidermaw", 22),
            ("flapip", 10),
            ("stackajack", 16),
            ("berryboo", 12),
            ("muffiend", 17),
            ("emberm", 14),
            ("smoulden", 19),
            ("cinderfen", 17),
            ("kensigard", 10),
        ] {
            let mut m = Model::new(
                [[255; 3], [239, 189, 99], [90, 57, 33], [0; 3]],
                Gaze::for_species(name),
            );
            append(&mut m, name);
            assert_eq!(m.parts.len(), expected);
            assert_eq!(m.owners.len(), m.mesh.positions.len());
            assert!(m.mesh.positions.iter().flatten().all(|p| p.is_finite()));
            for p in &m.parts {
                assert_eq!(p.indices.len(), 6 * (p.vertices.len() - 2));
                assert!(
                    m.owners[p.vertices.clone()]
                        .iter()
                        .all(|j| *j == m.owners[p.vertices.start])
                );
            }
        }
    }
}
