//! Four-frame cycles change the drawing independently of its trajectory.
//! Phase zero is the key pose that reads during the contact hold.
use super::design::{Design, Ink, Motif, Motion};
use super::drawing::Drawing;
use super::{lakes, night, sky};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Scene {
    Shoal,
    Skip,
    Kiln,
    Storm,
    Bur,
    Hatch,
    Curd,
    Ore,
    Spike,
    Rink,
    Owl,
    Decoy,
    Sod,
    Gust,
    Sonar,
    Dew,
    Sap,
    Tag,
    Stack,
    Rod,
    Smoke,
    Buoy,
    Sip,
    Serpent,
    Fence,
    Sun,
    Squall,
    Rewind,
    Talus,
    Chorus,
}

impl Scene {
    pub(super) fn draw(self, d: &mut Drawing, phase: u8) {
        use Scene::*;
        let phase = i32::from(phase);
        match self {
            Shoal | Skip | Kiln | Storm | Bur | Hatch | Curd | Ore | Spike | Rink => {
                lakes::draw(d, self, phase);
            }
            Owl | Decoy | Sod | Gust | Sonar | Dew | Sap | Tag | Stack | Rod => {
                night::draw(d, self, phase);
            }
            Smoke | Buoy | Sip | Serpent | Fence | Sun | Squall | Rewind | Talus | Chorus => {
                sky::draw(d, self, phase);
            }
        }
    }
}

pub(super) fn design(id: &str) -> Option<Design> {
    use Ink::*;
    use Scene::*;
    // Cel cycle, secondary sprite, two inks, caster gesture and cue pair.
    #[rustfmt::skip]
    let (scene, accent, ink, trim, gesture, cast, impact) = match id {
        "MINNOW_RUN" => (Shoal, Motif::Bubbles, Blue, Gold, "SWAY", "SFX_BUBBLEBEAM", "SFX_WATER_GUN"),
        "SHORE_SKIP" => (Skip, Motif::Ripple, Brown, Blue, "ARC", "SFX_WATER_GUN", "SFX_HEADBUTT"),
        "KILN_KICK" => (Kiln, Motif::Fire, Red, Gold, "STRIKE", "SFX_EMBER", "SFX_MEGA_PUNCH"),
        "STORM_HOOF" => (Storm, Motif::Bolt, Gold, Blue, "STAMP", "SFX_RAGE", "SFX_HORN_ATTACK"),
        "BUR_BURST" => (Bur, Motif::Leaf, Green, Brown, "DRAW", "SFX_VINE_WHIP", "SFX_POISON_STING"),
        "HATCH_CLOUD" => (Hatch, Motif::Wings, Gold, Green, "RISE", "SFX_RAZOR_WIND", "SFX_BIND"),
        "CURD_CRUNCH" => (Curd, Motif::Star, Gold, Red, "ARC", "SFX_METRONOME", "SFX_METRONOME"),
        "ORE_FANG" => (Ore, Motif::Agate, Gray, Red, "BRACE", "SFX_SHARPEN", "SFX_BITE"),
        "RAIL_SPIKE" => (Spike, Motif::Rail, Gray, Gold, "PUSH", "SFX_SWORDS_DANCE", "SFX_HORN_ATTACK"),
        "RINK_CHECK" => (Rink, Motif::Shard, Blue, Gray, "PUSH", "SFX_RAZOR_WIND", "SFX_HEADBUTT"),
        "OWL_HUSH" => (Owl, Motif::Moon, Gray, Gold, "CALL", "SFX_MOONLIGHT", "SFX_PSYCHIC"),
        "DECOY_DASH" => (Decoy, Motif::Wisp, Gray, Red, "SWAY", "SFX_LICK", "SFX_CUT"),
        "SOD_BREAK" => (Sod, Motif::Leaf, Brown, Green, "STAMP", "SFX_HEADBUTT", "SFX_RAGE"),
        "TAIL_GUST" => (Gust, Motif::Plume, Blue, Gold, "SWAY", "SFX_RAZOR_WIND", "SFX_SURF"),
        "CAVE_SONAR" => (Sonar, Motif::Ripple, Gray, Blue, "CALL", "SFX_SING", "SFX_PSYBEAM"),
        "DEW_CHIME" => (Dew, Motif::Drop, Red, Blue, "CALL", "SFX_MOONLIGHT", "SFX_SING"),
        "SAP_STING" => (Sap, Motif::Drop, Gold, Red, "STRIKE", "SFX_BIND", "SFX_POISON_STING"),
        "TAG_TEAM" => (Tag, Motif::Foot, Red, Blue, "STRIKE", "SFX_COMET_PUNCH", "SFX_MEGA_PUNCH"),
        "SNACK_STACK" => (Stack, Motif::Heart, Brown, Red, "DRAW", "SFX_LICK", "SFX_GIGA_DRAIN"),
        "ROD_BEND" => (Rod, Motif::Ripple, Brown, Blue, "ARC", "SFX_BIND", "SFX_SURF"),
        "COLD_SMOKE" => (Smoke, Motif::Wisp, Red, Gray, "CAST", "SFX_EMBER", "SFX_RAZOR_WIND"),
        "BUOY_BEAM" => (Buoy, Motif::Bolt, Red, Gold, "RISE", "SFX_BUBBLEBEAM", "SFX_PSYBEAM"),
        "NEEDLE_SIP" => (Sip, Motif::Drop, Gray, Red, "DRAW", "SFX_POISON_STING", "SFX_GIGA_DRAIN"),
        "SKY_SERPENT" => (Serpent, Motif::Aurora, Green, Blue, "ARC", "SFX_PSYCHIC", "SFX_RAGE"),
        "SNOW_FENCE" => (Fence, Motif::Flurry, Blue, Gray, "BRACE", "SFX_SHARPEN", "SFX_BIND"),
        "PRAIRIE_SUN" => (Sun, Motif::Petal, Gold, Green, "RISE", "SFX_VINE_WHIP", "SFX_MOONLIGHT"),
        "SQUALL_LINE" => (Squall, Motif::Drop, Gray, Blue, "CALL", "SFX_RAZOR_WIND", "SFX_SURF"),
        "FLASHBACK" => (Rewind, Motif::Spiral, Gold, Blue, "DRAW", "SFX_PSYBEAM", "SFX_PSYCHIC"),
        "TALUS_TRAP" => (Talus, Motif::Rock, Brown, Gray, "STAMP", "SFX_RAGE", "SFX_SHARPEN"),
        "DUSK_CHORUS" => (Chorus, Motif::Note, Blue, Gold, "CALL", "SFX_SING", "SFX_MOONLIGHT"),
        _ => return None,
    };
    Some(Design {
        main: Motif::Cel(scene, 0),
        accent,
        ink,
        trim,
        motion: Motion::Scene(scene),
        gesture,
        cast,
        impact,
    })
}
