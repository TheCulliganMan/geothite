//! Lazy Minnesota skins shared by battles, portraits and field actors.
//! The renderer has one immutable verified pack for the lifetime of its app.

use std::sync::{Mutex, OnceLock};

use bevy::prelude::{Mat4, Transform, Vec3};

use crate::regional_mesh;
use crate::species_rig::{self, Clip, Joint, Species, SpeciesRig};

#[path = "regional_expression.rs"]
mod expression;
#[path = "regional_gestures.rs"]
mod gestures;
#[path = "regional_motion.rs"]
mod motion;
#[path = "regional_sweep.rs"]
mod sweep;

pub(super) use gestures::sample_gesture;
pub(crate) use motion::{HopPose, PawSteps, bank_in_turn, look_into_turn, swim, travel, turn_head};

#[cfg(test)]
#[path = "regional_species_tests.rs"]
pub(crate) mod tests;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "regional_runtime_selection_tests.rs"]
mod runtime_selection_tests;

include!(concat!(env!("OUT_DIR"), "/regional_species.rs"));

struct CachedSkin {
    rig: SpeciesRig,
    paint: Paint,
}

enum Paint {
    // The studio's full palette is kept for normal appearances. Only
    // alternate appearances need to transfer the pack's two chromatic inks.
    Studio([[u8; 3]; 4]),
    Compact(Vec<[u8; 3]>),
}

static RIGS: [OnceLock<CachedSkin>; ROSTER.len()] = [const { OnceLock::new() }; ROSTER.len()];
// The field lookahead and the actual battle publisher can request the same
// skin. Serialize only that species' cold construction, not different species
// or any cached access. Missing/malformed pack art still retries honestly.
static BUILD_LOCKS: [Mutex<()>; ROSTER.len()] = [const { Mutex::new(()) }; ROSTER.len()];

pub fn regional_species_prepared(species: &str) -> bool {
    slot(species).is_some_and(|i| RIGS[i].get().is_some())
}

/// Original full-figure front and rear portrait from one verified species bank.
pub(crate) struct RegionalSpeciesArt {
    /// 56 × 56 two-bit pixels in row-major 8 × 8 tiles.
    pub front: Vec<u8>,
    /// 48 × 48 two-bit pixels in column-major 8 × 8 tiles.
    pub back: Vec<u8>,
    /// Normal sRGB anchors. Shiny variants share the same mesh and joints.
    pub palette: [[u8; 3]; 4],
}

impl RegionalSpeciesArt {
    pub(crate) fn complete(&self) -> bool {
        self.front.len() == 56 * 56 / 4
            && self.back.len() == 48 * 48 / 4
            && self.front.iter().any(|&v| v != 0)
            && self.back.iter().any(|&v| v != 0)
    }

    fn read(token: &str, mut read: impl FnMut(&str) -> Option<Vec<u8>>) -> Option<Self> {
        let directory = format!("gfx/pokemon/{token}");
        let bytes: [u8; 8] = read(&format!("{directory}/normal.gbcpal"))?
            .try_into()
            .ok()?;
        let palette = std::array::from_fn(|i| {
            let word = u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]);
            [0_u32, 5, 10].map(|shift| {
                let value = ((word >> shift) & 31) as u8;
                (value << 3) | (value >> 2)
            })
        });
        Some(Self {
            front: read(&format!("{directory}/front.2bpp"))?,
            back: read(&format!("{directory}/back.2bpp"))?,
            palette,
        })
    }
}

fn slot(name: &str) -> Option<usize> {
    if name.as_bytes().first()?.is_ascii_uppercase() {
        ROSTER.binary_search_by(|item| item.0.cmp(name)).ok()
    } else {
        ROSTER.binary_search_by(|item| item.1.cmp(name)).ok()
    }
}

/// Whether the canonical runtime ID belongs to the active Minnesota roster.
pub fn is_regional_species(name: &str) -> bool {
    slot(name).is_some()
}

/// Prepare an active regional species on first sight. The callback receives
/// relative runtime-file keys and is skipped for cached or unknown
/// IDs. A missing or malformed bank returns false without caching a substitute.
pub fn prepare_regional_species(species: &str, read: impl FnMut(&str) -> Option<Vec<u8>>) -> bool {
    let Some(i) = slot(species) else { return false };
    let name = ROSTER[i].1;
    if RIGS[i].get().is_none() {
        let _lock = BUILD_LOCKS[i].lock().unwrap_or_else(|err| err.into_inner());
        if RIGS[i].get().is_some() {
            return true;
        }
        let _trace = crate::loading_trace::span(
            "battle.species_build",
            || serde_json::json!({"species":species,"thread":std::thread::current().name()}),
        );
        let Some(art) = RegionalSpeciesArt::read(name, read).filter(RegionalSpeciesArt::complete)
        else {
            return false;
        };
        let Some(figure) = prepare_skin(i, name, &art) else {
            return false;
        };
        let cached = RIGS[i].get_or_init(|| figure);
        crate::battle_view::warm_species_visibility(&cached.rig);
    }
    true
}

fn prepare_skin(index: usize, name: &'static str, art: &RegionalSpeciesArt) -> Option<CachedSkin> {
    #[cfg(not(target_arch = "wasm32"))]
    if name != "kettlurk" {
        match species_rig::studio::figure(name, FIGURES[index]) {
            Ok(rig) => return Some(CachedSkin { rig, paint: Paint::Studio(art.palette) }),
            Err(error) => bevy::log::warn!("Could not open {name} studio figure: {error}"),
        }
    }
    // Kettlurk's independently authored flowing breaker has the verified
    // native water-loft UVs, crest and weighted spray roots. Keep that live
    // model, not the studio's earlier muscular closed-ring interpretation.
    // The editable studio asset remains included; other species still take
    // the studio path. Portable builds and decode failures use compact art.
    #[cfg(target_arch = "wasm32")]
    let _ = index;
    let mut model = regional_mesh::build(name, art)?;
    let paint = Paint::Compact(std::mem::take(&mut model.paint));
    Some(CachedSkin { rig: skin(name, model), paint })
}

pub(crate) fn rig(species: &str) -> Option<&'static SpeciesRig> {
    Some(&RIGS[slot(species)?].get()?.rig)
}

/// Repaint a cached Minnesota skin in its original vertex order. Return
/// false for other rigs, which have no authored pigment weights.
pub(crate) fn apply_palette(
    rig: &SpeciesRig,
    palette: [[u8; 3]; 4],
    colors: &mut [[f32; 4]],
) -> bool {
    let Some(skin) = slot(rig.species.name()).and_then(|i| RIGS[i].get()) else {
        return false;
    };
    if !std::ptr::eq(rig, &skin.rig) {
        return false;
    }
    match &skin.paint {
        Paint::Studio(normal) => {
            species_rig::studio::repaint(&rig.neutral.colors, *normal, palette, colors);
        }
        Paint::Compact(paint) => regional_mesh::apply_palette(paint, palette, colors),
    }
    true
}

pub(crate) fn actor_id(species: &str, art: &str) -> Option<&'static str> {
    let i = slot(species)?;
    let id = ROSTER[i].0;
    (species == id && RIGS[i].get().is_some() && matches_actor_art(i, art)).then_some(id)
}

fn matches_actor_art(i: usize, art: &str) -> bool {
    // Surf mounts publish icon_monster. A field object without
    // a directional bank publishes its species' own shared menu icon instead.
    // All of these require an explicit species ID from the publisher.
    let token = ROSTER[i].1;
    let bank = art
        .strip_prefix("pokemon_overworld:")
        .and_then(|s| s.split_once(':'));
    art == "icon_monster"
        || art == MENU_ICONS[i]
        || art == token
        || bank
            .is_some_and(|(name, variant)| name == token && matches!(variant, "normal" | "shiny"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gait {
    Step,
    Bound,
    Hop,
    Wing,
    Swim,
    Hover,
    Slide,
}

pub(super) fn walk_cycle(mode: Gait) -> f32 {
    match mode {
        Gait::Bound => 1.12,
        Gait::Hop => 0.74,
        _ => 0.78,
    }
}

/// Movement follows the species' anatomy. Voyagear can walk on land
/// and paddle in water without switching to a different character.
pub(crate) fn gait(name: &str) -> Option<Gait> {
    let token = ROSTER[slot(name)?].1;
    Some(match token {
        "rustlebee" | "patchebee" | "rivetqueen" | "mayquip" | "hatchrush" | "midgebit"
        | "skeeterex" | "dakotaskip" | "silohawk" | "canalarm" | "mothosaic" | "mosquitan"
        | "gloamowl" | "hushbat" | "deepulse" | "noctector" | "bankwing" | "squallfin"
        | "whitewhirl" | "rimefoil" => Gait::Wing,
        "sparkveil" | "aurorill" | "polarisma" | "flourgeist" | "doublehex" | "berryboo"
        | "loomlet" | "inverveil" | "flossail" | "parafloss" | "wreckquiem" | "mitwist"
        | "mispair" | "shawlter" | "kettlurk" => Gait::Hover,
        "jiglet" | "trollure" | "crappeller" | "lutebrisk" | "cinderfin" | "brinebraze"
        | "scutlet" | "barbelisk" | "pinglet" | "paddarray" | "rillbow" | "torrout" | "keypout"
        | "latchusk" | "pikeling" | "pikeman" | "musketunge" => Gait::Swim,
        "kindlit" | "rimepelt" | "borealynx" | "verdigrim" | "trailpup" | "pathfang"
        | "waywolf" | "sodcalf" | "rumblehide" | "thundraze" | "babehemoth" | "velvawn"
        | "shedstag" | "wadebud" | "rakehorn" | "marshrack" | "crookit" | "crookveil"
        | "settkit" | "braclaw" | "riftmaul" | "cubluff" | "talursa" | "castorock"
        | "castoroar" | "cacheek" | "furrowbank" | "bristub" | "latchquill" | "tactunnel" => {
            Gait::Bound
        }
        "pouchid" | "chorip" | "choirbog" | "clickit" | "windhopper" | "flurrit" | "hareskift"
        | "pendulop" | "jotlet" | "pipcorn" | "pufflare" | "curdlet" | "squeakurd" | "flapip"
        | "snowpip" => Gait::Hop,
        "snugslug" | "mantlsnail" | "cloisterra" | "hushiss" | "castanake" | "lasserp"
        | "knotitan" | "sludgeski" | "tesslarv" | "wrigglet" | "skimnymph" => Gait::Slide,
        _ => Gait::Step,
    })
}

/// Battle support follows the native resting sprite, not the field travel
/// gait or elemental typing. The Kettle guardian glides in the overworld
/// but is braced on two solid wave feet during its Swirl combat gestures.
pub(crate) fn battle_support_gait(name: &str, travel: Gait) -> Gait {
    if name.eq_ignore_ascii_case("kettlurk") {
        Gait::Step
    } else {
        travel
    }
}


pub(crate) fn aquatic(name: &str) -> bool {
    gait(name) == Some(Gait::Swim)
        || matches!(
            name,
            "birchit"
                | "portabeau"
                | "voyagear"
                | "loobit"
                | "yodeloon"
                | "reverloon"
                | "hissip"
                | "crosspout"
                | "contrakett"
                | "mudnip"
                | "bankmaw"
                | "kettlurk"
                | "chorip"
                | "choirbog"
                | "rondive"
                | "tugget"
                | "lakernaut"
                | "tapduck"
                | "dartduck"
                | "greytag"
        )
}

pub(crate) const BODY: usize = 1;
pub(crate) const HEAD: usize = 2;
pub(crate) const LEFT: usize = 3;
pub(crate) const RIGHT: usize = 4;
pub(crate) const LEFT_FOOT: usize = 5;
pub(crate) const RIGHT_FOOT: usize = 6;
pub(crate) const CREST: usize = 7;
pub(crate) const RIGHT_CREST: usize = 8;
pub(crate) const LEFT_TIP: usize = 9;
pub(crate) const RIGHT_TIP: usize = 10;
pub(crate) const LEFT_HIND: usize = 11;
pub(crate) const RIGHT_HIND: usize = 12;
pub(crate) const JOINTS: usize = RIGHT_HIND + 1;
// Local hinges inherit the sampled pose of their parent, including any
// field turn or gait applied after the main clip. Paired eyes follow them.
pub(crate) const JAW: usize = JOINTS;
pub(crate) const BRUSH: usize = JAW + 1;
pub(crate) const LEFT_BROW: usize = BRUSH + 1;
pub(crate) const RIGHT_BROW: usize = LEFT_BROW + 1;
pub(crate) const EYES: usize = RIGHT_BROW + 1;
/// A socket, a moving pupil and an independently closing upper edge.
pub(crate) const EYE_TRACKS: usize = 3;

fn smooth(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Use the sculpt's part assignments so markings, eyes and teeth follow
/// their actual owner, even on a broad muzzle or an asymmetric tail.
fn influences(joint: usize, p: Vec3, pivot: Vec3, mode: Gait, half: f32) -> ([usize; 4], [f32; 4]) {
    let limb = match joint {
        LEFT | RIGHT | LEFT_TIP | RIGHT_TIP if mode == Gait::Wing => {
            // The vein, pigment and membrane can occupy separate lofts.
            // Share one bend field along the span so they stay together.
            let (arm, tip) = if matches!(joint, LEFT | LEFT_TIP) {
                (LEFT, LEFT_TIP)
            } else {
                (RIGHT, RIGHT_TIP)
            };
            let span = p.x.abs() / half;
            let flight = smooth((span - 0.16) / 0.30);
            let wrist = smooth((span - 0.52) / 0.34);
            return (
                [tip, arm, BODY, 0],
                [wrist, flight - wrist, 1. - flight, 0.],
            );
        }
        LEFT_FOOT | RIGHT_FOOT if mode == Gait::Swim => {
            let side = if joint == LEFT_FOOT { -1. } else { 1. };
            let stroke = smooth(side * (p.x - pivot.x) / 0.18);
            return ([joint, BODY, 0, 0], [stroke, 1. - stroke, 0., 0.]);
        }
        LEFT_FOOT | RIGHT_FOOT | LEFT_HIND | RIGHT_HIND => {
            let hip = if matches!(mode, Gait::Swim | Gait::Wing | Gait::Hover) {
                0.
            } else {
                smooth((p.y - 0.12) / 0.32)
            };
            return ([joint, BODY, 0, 0], [1. - hip, hip, 0., 0.]);
        }
        LEFT | RIGHT => (BODY, 0.24),
        CREST | RIGHT_CREST => (HEAD, 0.14),
        LEFT_TIP => (LEFT, 0.18),
        RIGHT_TIP => (RIGHT, 0.18),
        _ => (BODY, 0.),
    };
    // Grounded torsos (e.g. coils and shell rims) also need a stationary
    // support at the floor. Tuck flying and swimming parts with their body.
    let anchored = !matches!(mode, Gait::Wing | Gait::Hover | Gait::Swim);
    let free = if anchored { smooth(p.y / 0.22) } else { 1. };
    let parent = if limb.1 > 0. {
        0.65 * (1. - smooth(p.distance(pivot) / limb.1))
    } else {
        0.
    };
    (
        [joint, limb.0, 0, 0],
        [free * (1. - parent), free * parent, 1. - free, 0.],
    )
}

// A Kettlurk arm is one water surface, not separately capped upper
// arm and palm pieces. Use the actual authored loft ring parameter for
// a continuous body / arm / distal skin field. The whitewater seam
// samples precisely the same longitudinal interval as its parent.
fn kettlurk_arm_bearing(t: f32, arm: usize) -> ([usize;4], [f32;4]) {
    let tip=if arm==LEFT {LEFT_TIP} else {RIGHT_TIP};
    let entered=smooth((t-0.03)/0.25);
    let distal=smooth((t-0.43)/0.38);
    ([BODY,arm,tip,0],[1.0-entered,entered*(1.0-distal),entered*distal,0.0])
}
// A crashing wave is not a rigid torso beneath a separately swinging
// helmet. All intersecting crest, curtain and foam surfaces share the
// same vertical deformation field; the lower wash remains planted.
// Start the headward transition just above the actual side-current
// roots, so their independent BODY/ARM/TIP bearing remains exact.
fn kettlurk_crest_bearing(y: f32) -> ([usize;4], [f32;4]) {
    let body_free = smooth(y / 0.22);
    let head = smooth((y - 0.57) / 0.15);
    ([BODY,HEAD,0,0], [body_free * (1. - head), body_free * head, 1. - body_free, 0.])
}
fn kettlurk_arm_ring_t(vertex:usize,n:usize,sides:usize,lo:f32,hi:f32)->f32 {
    lo + (hi - lo) * crate::kettlurk_flow::loft_ring_t(vertex, n, sides)
}

// Pitchwick and Pyropine have short branching living roots. Both the main
// root and its external secondary toe share this spatial deformation field;
// the buried cap sees the precise low heartwood support, the tips keep the
// original swinging-foot field. Use the measured finished root cap height
// rather than a generic tall-leg hip (which is above their entire root).
fn pine_root_bearing(foot: usize, y: f32, root_y: f32) -> ([usize;4],[f32;4]) {
    let attached = smooth((y / root_y - 0.28) / 0.57);
    let free = smooth(y / 0.22);
    let hip = smooth((y - 0.12) / 0.32);
    ([foot, BODY, 0, 0], [
        (1. - attached) * (1. - hip),
        (1. - attached) * hip + attached * free,
        attached * (1. - free),
        0.,
    ])
}

// The real bat shoulder begins at the thorax and the long raised ridge
// terminates at the thumb. A common span field keeps the thin membrane,
// bony leading arm, and wrist thumb together through the native wingbeat.
fn flying_bat_bearing(arm: usize, x: f32, joints: &[Joint]) -> ([usize; 4], [f32; 4]) {
    let tip = if arm == LEFT { LEFT_TIP } else { RIGHT_TIP };
    let shoulder_x = joints[arm].bind.translation.x.abs();
    let wrist_x = joints[tip].bind.translation.x.abs();
    let upper = (wrist_x - shoulder_x).max(0.001);
    let span = x.abs();
    let attached = smooth((span - shoulder_x) / (0.44 * upper));
    let flex = smooth((span - wrist_x + 0.24 * upper) / (0.74 * upper));
    ([BODY, arm, tip, 0], [1. - attached, attached * (1. - flex), attached * flex, 0.])
}
fn skin(name: &'static str, mut model: regional_mesh::Model) -> SpeciesRig {
    let mode = gait(name).expect("regional rig belongs to an active species");
    regional_mesh::finish::map(&mut model, name, mode);
    let neutral = model.mesh;
    let bounds = species_rig::point_bounds(neutral.positions.iter().copied().map(Vec3::from_array));
    let half = (bounds.1.x - bounds.0.x) * 0.5;
    let support_mode = battle_support_gait(name, mode);
    let [right, right_tip] = model.tail.unwrap_or([
        Vec3::new(0.39 * half, 0.52, 0.),
        Vec3::new(0.70 * half, 0.52, 0.),
    ]);
    let foot = |joint, side| {
        if mode != Gait::Swim {
            return Vec3::new(side * 0.32 * half, 0.18, 0.);
        }
        // A swept tail shifts the model's center. Hinge each pectoral fin
        // on its own inner quarter so the root stays tucked into the flank.
        let (lo, hi) = species_rig::point_bounds(
            neutral
                .positions
                .iter()
                .zip(&model.owners)
                .filter(|(_, owner)| **owner == joint)
                .map(|(&p, _)| Vec3::from_array(p)),
        );
        let mid = (lo + hi) * 0.5;
        mid.with_x(mid.x - side * (hi.x - lo.x) * 0.25)
    };
    let mut joints: Vec<_> = [
        ("root", Vec3::ZERO),
        ("body", Vec3::new(0., 0.27, 0.)),
        ("head", model.neck),
        ("left", Vec3::new(-0.39 * half, 0.52, 0.)),
        ("right", right),
        ("foot_left", foot(LEFT_FOOT, -1.)),
        ("foot_right", foot(RIGHT_FOOT, 1.)),
        ("crest", Vec3::new(-0.26 * half, 0.77, 0.)),
        ("crest_right", Vec3::new(0.12 * half, 0.77, 0.)),
        ("tip_left", Vec3::new(-0.70 * half, 0.52, 0.)),
        ("tip_right", right_tip),
        ("hind_left", Vec3::new(-0.32 * half, 0.18, -0.24)),
        ("hind_right", Vec3::new(0.32 * half, 0.18, -0.24)),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (part, fallback))| {
        let pivot = model.hinges[i].unwrap_or(fallback);
        Joint {
            name: format!("{name}/{part}"),
            parent: (i != 0).then_some(0),
            bind: Transform::from_translation(pivot),
            inverse_bind: Mat4::from_translation(-pivot),
        }
    })
    .collect();
    for (part, parent) in [
        ("jaw", HEAD),
        ("brush", BODY),
        ("brow_left", HEAD),
        ("brow_right", HEAD),
    ] {
        let origin = joints[parent].bind.translation;
        let pivot = model.hinges[joints.len()].unwrap_or(origin);
        joints.push(Joint {
            name: format!("{name}/{part}"),
            parent: Some(parent),
            bind: Transform::from_translation(pivot - origin),
            inverse_bind: Mat4::from_translation(-pivot),
        });
    }
    for (i, line) in model.eyes.iter().enumerate() {
        let parent = joints[line.parent].bind.translation;
        let axis = parent.with_y(line.height);
        let focus = Vec3::Z * line.radius;
        let lid = joints.len();
        joints.push(Joint {
            name: format!("{name}/lid_{i}"),
            parent: Some(line.parent),
            bind: Transform::from_translation(axis - parent),
            inverse_bind: Mat4::from_translation(-axis),
        });
        joints.push(Joint {
            name: format!("{name}/focus_{i}"),
            parent: Some(lid),
            bind: Transform::from_translation(focus),
            inverse_bind: Mat4::from_translation(-axis - focus),
        });
        joints.push(Joint {
            name: format!("{name}/edge_{i}"),
            parent: Some(line.parent),
            bind: Transform::from_translation(axis - parent),
            inverse_bind: Mat4::from_translation(-axis),
        });
    }
    let clips = Clip::ALL.map(|clip| gestures::animation(name, support_mode, half, clip, &joints));
    // The stationary root has no track. Fit the animated joints once here,
    // keeping all frame-by-frame skinning and camera work unchanged.
    let sweeps: [_; JOINTS - 1] = std::array::from_fn(|i| sweep::Sweep::from_clips(&clips, i));
    let mut animated = bounds;
    let mut indices = Vec::with_capacity(neutral.positions.len());
    let mut weights = Vec::with_capacity(neutral.positions.len());
    // Original Mispair is two physically sewn mittens. The single
    // continuous cord has a rigid attachment at each end and a smooth
    // transition between them, rather than inheriting the body root.
    let knit = (name=="mispair").then(|| {
        let part=model.parts.iter().find(|p|p.name=="1/knit tether")
            .expect("native Mispair sewn cord");
        let (lo,hi)=species_rig::point_bounds(part.vertices.clone()
            .map(|v|Vec3::from_array(neutral.positions[v])));
        (part.vertices.clone(),lo.x,hi.x)
    });
    let cascade_arm_parts=if name=="kettlurk" {
        model.parts.iter().filter_map(|p| {
            // Distal fingers grow from the curled water sheet. They used to
            // take the legacy wrist radius rule (partly ARM even where the
            // palm was fully TIP), opening a crease as the water unfurled.
            // Register the root to the identical bearing ring used by the
            // moving surface texture, then carry its influence to the tip.
            if p.name.contains("/curved web finger-") {
                let arm = if p.name.starts_with(&format!("{LEFT_TIP}/")) { LEFT } else { RIGHT };
                let parent = model.parts.iter().find(|part| {
                    part.name.starts_with(&format!("{arm}/")) && part.name.contains("/upper current arm-")
                }).expect("bearing Kettlurk curtain");
                let (_, lo) = crate::kettlurk_flow::nearest_loft_ring(
                    &neutral.positions[parent.vertices.clone()], 20, neutral.positions[p.vertices.start]
                );
                return Some((p.vertices.clone(), arm, 16, lo, 1.0));
            }
            let (sides,lo,hi)=if p.name.contains("/upper current arm-") {(20,0.0,1.0)}
                else if p.name.contains("/arm whitewater seam-") {(8,0.09,0.96)}
                else {return None;};
            let arm=if p.name.starts_with(&format!("{LEFT}/")) {LEFT} else {RIGHT};
            Some((p.vertices.clone(),arm,sides,lo,hi))
        }).collect::<Vec<_>>()
    } else {Vec::new()};
    // The continuous body, crest, neck and foam ribbons must deform as
    // the SAME water surface, not merely the same named anatomy owner.
    let rolling_crest_parts = if name == "kettlurk" {
        model.parts.iter().filter(|p| [
            "/interwoven current-", "/surface foam eddy ribbon-",
            "/raised blade of spiral foam-", "/slanted neck and shoulder surge-",
            "/dark angular inner current cut-", "/dark angular upper current cut-",
        ].iter().any(|label|p.name.contains(label)))
        .map(|p|p.vertices.clone()).collect::<Vec<_>>()
    } else { Vec::new() };
    // Whitewhirl's three long curved streamers are genuine tail feathers,
    // not frozen spikes on its torso. Retain the exact source loft and pin
    // the first rings to BODY; only the distal fan follows the local hinge.
    let tail_streamers = if name == "whitewhirl" {
        model.parts.iter().filter(|p| p.name.contains("/attached tail feather streamer-"))
            .map(|p| p.vertices.clone()).collect::<Vec<_>>()
    } else { Vec::new() };
    let pine_root_y = if matches!(name, "pitchwick" | "pyropine") {
        let root = model.parts.iter().find(|p| p.name.contains("/grounded living root-") &&
            p.name.starts_with(&format!("{LEFT_FOOT}/"))).expect("authored living root cap");
        Some(neutral.positions[root.vertices.start][1])
    } else { None };
    // Whitetail sculpt separates throat/scruff from the torso for native
    // pigment authoring. Blend its actual longitudinal loft into the head,
    // rather than rotating a rigid head over a frozen cylindrical neck.
    let deer_neck=if matches!(name,"velvawn"|"shedstag") {
        model.parts.iter().find(|p|p.name.contains("/arched deer throat and scruff-"))
            .map(|p|p.vertices.clone())
    } else {None};
    for (vertex, (&point, owner)) in neutral.positions.iter().zip(model.owners).enumerate() {
        let p = Vec3::from_array(point);
        let (bearing, blend) = if let Some((range,arm,sides,lo,hi))=cascade_arm_parts.iter().find(|(r,_,_,_,_)|r.contains(&vertex)) {
            kettlurk_arm_bearing(kettlurk_arm_ring_t(vertex-range.start,range.len(),*sides,*lo,*hi),*arm)
        } else if rolling_crest_parts.iter().any(|r|r.contains(&vertex)) {
            kettlurk_crest_bearing(p.y)
        } else if let Some(root_y) = pine_root_y
            && matches!(owner, LEFT_FOOT | RIGHT_FOOT) {
            pine_root_bearing(owner, p.y, root_y)
        } else if deer_neck.as_ref().is_some_and(|r|r.contains(&vertex)) {
            let head=smooth((p.y-0.48)/0.23);
            ([BODY,HEAD,0,0],[1.-head,head,0.,0.])
        } else if matches!(name, "deepulse" | "noctector") && matches!(owner, LEFT | RIGHT | LEFT_TIP | RIGHT_TIP) {
            let arm = if matches!(owner, LEFT | LEFT_TIP) { LEFT } else { RIGHT };
            flying_bat_bearing(arm, p.x, &joints)
        } else if let Some(range) = tail_streamers.iter().find(|r| r.contains(&vertex)) {
            let i = vertex - range.start;
            let rows = 1 + (range.len() - 2) / 24;
            let t = if i == 0 { 0. } else if i == range.len() - 1 { 1. }
                else { (1 + (i - 1) / 24) as f32 / rows as f32 };
            let tail = smooth((t - 0.07) / 0.58);
            ([BODY, BRUSH, 0, 0], [1. - tail, tail, 0., 0.])
        } else if let Some((range,lo,hi))=&knit
            && range.contains(&vertex) {
            let right=smooth((p.x-lo-0.04)/(hi-lo-0.08));
            ([LEFT,RIGHT,0,0],[1.-right,right,0.,0.])
        } else if matches!(name, "pasquib" | "thawbonnet") && matches!(owner, LEFT_FOOT | RIGHT_FOOT) {
            // Both authored stages have identical short curled stem feet, with their
            // inner caps buried at y=22 in a 109-unit stem/crown model.
            // The generic long-leg hip blend leaves those caps mostly on
            // the swinging foot, even though they are inside the living
            // stem. Use the exact stem's ground/body field at the root,
            // smoothly joining the original walking-foot field below it.
            let attached = smooth((p.y - 0.06) / 0.10);
            let free = smooth(p.y / 0.22);
            let hip = smooth((p.y - 0.12) / 0.32);
            ([owner, BODY, 0, 0], [
                (1. - attached) * (1. - hip),
                (1. - attached) * hip + attached * free,
                attached * (1. - free),
                0.,
            ])
        } else if owner >= JOINTS {
            ([owner, 0, 0, 0], [1., 0., 0., 0.])
        } else {
            // Ground only the bearing joints and low torso. Kettlurk's long
            // hanging claw tips come close to the floor but are never feet;
            // retain the free Hover arm weights so a planted Swirl does not
            // stretch the distal fingers against a stationary root.
            let part_mode = if matches!(owner, BODY | LEFT_FOOT | RIGHT_FOOT | LEFT_HIND | RIGHT_HIND) {
                support_mode
            } else {
                mode
            };
            influences(owner, p, joints[owner].bind.translation, part_mode, half)
        };
        let mut low = p - Vec3::splat(0.0001);
        let mut high = p + Vec3::splat(0.0001);
        for (joint, weight) in bearing.into_iter().zip(blend) {
            if joint == 0 || weight == 0. {
                continue;
            }
            let (joint, local) = if joint >= EYES {
                let line = &model.eyes[(joint - EYES) / EYE_TRACKS];
                // The lid can close down to its axis. Include that entire
                // stroke and the pupil's short excursion in any orientation.
                (line.parent, (p.y - line.height).abs() + 0.64 * line.radius)
            } else if joint >= JOINTS {
                let parent = joints[joint].parent.expect("local hinge has a parent");
                let pivot = joints[parent].bind.translation + joints[joint].bind.translation;
                (parent, expression::excursion(joint, p.distance(pivot)))
            } else {
                (joint, 0.)
            };
            let (min, max) = sweeps[joint - 1].displacement(p - joints[joint].bind.translation);
            low += weight * (min - Vec3::splat(local));
            high += weight * (max + Vec3::splat(local));
        }
        animated.0 = animated.0.min(low);
        animated.1 = animated.1.max(high);
        indices.push(bearing.map(|i| i as u16));
        weights.push(blend);
    }
    SpeciesRig {
        species: Species::Procedural(name),
        relief: Default::default(),
        studio: None,
        anatomy: model.parts,
        source_normals: neutral.normals.clone(),
        neutral,
        neutral_bounds: bounds,
        animated_bounds: animated,
        joint_indices: indices,
        joint_weights: weights,
        joints,
        clips,
        materials: Vec::new(),
        hover_clearance: 0.,
        motion_limbs: Vec::new(),
        crawl_segments: Vec::new(),
        walk_legs: Vec::new(),
        walk_cycle: walk_cycle(mode),
        ground_vertices: Vec::new(),
        flop_folds: Vec::new(),
    }
}
