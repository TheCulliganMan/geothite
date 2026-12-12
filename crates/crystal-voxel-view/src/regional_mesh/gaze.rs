//! Family-specific eye proportions. The forelock, lids and pupil can move
//! independently, so shape the open eye once before assigning skin weights.

use bevy::prelude::Vec3;

use crate::mesh::SurfaceMeshData;

#[derive(Clone, Copy)]
pub(crate) enum Gaze {
    Bright,
    Gentle,
    Watchful,
    Feral,
    Steady,
    Veiled,
    Bold,
}

impl Gaze {
    pub(crate) fn for_species(name: &str) -> Self {
        match name {
            "pouchid" | "birchit" | "kindlit" | "nibbin" | "trailpup" | "flurrit" | "pendulop"
            | "settkit" | "bristub" | "wadebud" | "chislet" | "doughlin" | "pufflare"
            | "popummel" | "pailbaron" | "muffiend" | "cidermaw" | "crispip" | "podlet"
            | "riceling" | "wickit" | "pipcorn" | "sparkveil" | "burrowbill" | "tapduck"
            | "pipboom" | "snowpip" | "bluestip" | "tussnip" | "wrigglet" | "zapsap"
            | "burrbud" | "pinit" | "jiglet" | "scutlet" | "pinglet" | "keypout" | "flapip"
            | "totlit" | "crumcone" | "pipulse" | "rustlebee" | "loobit" | "knotlet"
            | "riffbit" | "mudnip" => Self::Bright,
            "slipperina" | "cyprielle" | "reedraft" | "mothosaic" | "rimefoil" | "buttermuse"
            | "shawlter" | "berryboo" | "parafloss" | "velvawn" | "hareskift" | "curdlet"
            | "oatlet" | "bitterry" | "flossail" | "mitwist" | "mispair" | "pupump" | "silksod"
            | "prairion" | "aurorill" | "polarisma" | "mayquip" | "tesslarv" | "skimnymph"
            | "dakotaskip" | "paddarray" | "lutebrisk" | "rillbow" | "siphlet" => Self::Gentle,
            "owletch" | "hollowl" | "gloamowl" | "hushbat" | "deepulse" | "noctector"
            | "clinklaw" | "trapnack" | "mantlsnail" | "snugslug" | "cloisterra" | "pothollow"
            | "chorip" | "choirbog" | "driptip" | "leechimp" | "leechurge" | "obelurk"
            | "hatchit" | "doublehex" | "splitbeam" | "dewdant" | "clickit" | "midgebit"
            | "rondive" | "jotlet" | "bandrake" | "agatot" | "vanechick" | "patchebee"
            | "hatchrush" | "trollure" | "crappeller" | "cinderfin" | "barbelisk" | "pikeling"
            | "rekink" | "hissip" => Self::Watchful,
            "borealynx" | "rimepelt" | "castanake" | "hushiss" | "lasserp" | "knotitan"
            | "pikeman" | "musketunge" | "bankmaw" | "cascavolt" | "revertail" | "verdigrim"
            | "crookveil" | "taconarch" | "prairondo" | "silohawk" | "mosquitan" | "skeeterex"
            | "brinebraze" | "torrout" | "latchusk" => Self::Feral,
            "sodcalf" | "rumblehide" | "thundraze" | "babehemoth" | "rakehorn" | "marshrack"
            | "shedstag" | "driftpeg" | "fencicle" | "rimeguard" | "cindore" | "pelletor"
            | "mesablast" | "fortigard" | "pucklet" | "skatuff" | "goalossus" | "scraplow"
            | "plowzer" | "sludgeski" | "wreckquiem" | "tugget" | "lakernaut" | "taconib"
            | "pelletank" | "cartick" | "haulgeist" | "emberm" | "smoulden" | "cinderfen"
            | "kensigard" | "casserogre" | "stackajack" | "barricant" | "crosspout"
            | "contrakett" => Self::Steady,
            "pasquib" | "thawbonnet" | "vernacape" | "flourgeist" | "loomlet" | "inverveil"
            | "kettlurk" | "trilume" | "panoplite" | "karstalker" | "sinknook" | "recallisk"
            | "memofold" => Self::Veiled,
            _ => Self::Bold,
        }
    }

    /// Pupil radii in units of the eye height, before shaping the socket.
    pub(super) fn pupil(self) -> Vec3 {
        let (x, y) = match self {
            Self::Feral => (0.29, 0.72),
            Self::Steady => (0.54, 0.52),
            Self::Bright | Self::Watchful => (0.52, 0.67),
            Self::Gentle => (0.45, 0.70),
            Self::Veiled | Self::Bold => (0.41, 0.64),
        };
        Vec3::new(x, y, 0.18)
    }

    /// Shear the whole assembly, including the moving pupil and both
    /// catchlights. The outer corner turns back to sit on the cheek.
    pub(super) fn shape(self, mesh: &mut SurfaceMeshData, first: usize, center: Vec3, r: f32) {
        let (width, height, slope, arch) = match self {
            Self::Bright => (1.11, 1.06, -0.04, 0.09),
            Self::Gentle => (0.97, 1.08, -0.20, 0.12),
            Self::Watchful => (1.20, 0.98, 0.04, 0.04),
            Self::Feral => (1.14, 0.83, 0.32, -0.18),
            Self::Steady => (1.12, 0.81, 0.08, -0.09),
            Self::Veiled => (0.86, 1.07, 0.13, 0.03),
            Self::Bold => (1.06, 0.94, 0.21, -0.12),
        };
        let side = center.x.signum();
        let turn = 0.16 * side;
        for (p, n) in mesh.positions[first..]
            .iter_mut()
            .zip(&mut mesh.normals[first..])
        {
            let mut delta = Vec3::from_array(*p) - center;
            let x = delta.x;
            delta.y = height * delta.y + x * (side * slope - arch * x / r);
            delta.z -= turn * x;
            delta.x *= width;
            *p = (center + delta).to_array();

            // Inverse transpose of the local width, tilt and curvature.
            let mut normal = Vec3::from_array(*n);
            normal.y /= height;
            normal.x = (normal.x - (side * slope - 2. * arch * x / r) * normal.y + turn * normal.z)
                / width;
            *n = normal.normalize().to_array();
        }
    }
}
