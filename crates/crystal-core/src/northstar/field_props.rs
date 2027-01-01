//! Shared field identities and 16-pixel artwork for Northstar objects.

/// The object shown on one walking square. A marker shows the flag players
/// navigate by, while its removable cord is the item they carry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FieldProp {
    Ball,
    CityNote,
    Kite,
    Net,
    NorthCord,
    EastCord,
    MeterCase,
    EggCase,
    Candy,
}

pub(crate) fn is_city_note(map: &str, sprite: &str, script: &str) -> bool {
    sprite == "SPRITE_PAPER"
        && matches!(map, "MnMinneapolis" | "MnStPaul")
        && script.starts_with("MnCityNote")
}

impl FieldProp {
    /// Resolve the native sprite token independently of the script it runs.
    pub fn from_sprite(sprite: &str) -> Option<Self> {
        match sprite {
            "SPRITE_POKE_BALL" => Some(Self::Ball),
            "SPRITE_MN_BLUE_KITE" => Some(Self::Kite),
            "SPRITE_MN_SURVEY_NET" => Some(Self::Net),
            "SPRITE_MN_NORTH_CORD" => Some(Self::NorthCord),
            "SPRITE_MN_EAST_CORD" => Some(Self::EastCord),
            "SPRITE_MN_METER_CASE" => Some(Self::MeterCase),
            "SPRITE_MN_EGG_CASE" => Some(Self::EggCase),
            "SPRITE_MN_RARE_CANDY" => Some(Self::Candy),
            _ => None,
        }
    }

    /// Resolve scripted props on older packs that used a ball for every pickup.
    /// Supplies and starter choices use the same small ball.
    pub fn for_object(map: &str, sprite: &str, script: &str) -> Option<Self> {
        if !map.starts_with("Mn") {
            return None;
        }
        if is_city_note(map, sprite, script) {
            return Some(Self::CityNote);
        }
        match (Self::from_sprite(sprite)?, script) {
            (Self::Ball, "MnSouthKiteBundle") => Some(Self::Kite),
            (Self::Ball, "MnWatchNet") => Some(Self::Net),
            (Self::Ball, "MnWatchNorthMarker") => Some(Self::NorthCord),
            (Self::Ball, "MnWatchEastMarker") => Some(Self::EastCord),
            (Self::Ball, "MN_R09_SURVEY_CACHE") => Some(Self::MeterCase),
            (Self::Ball, "MN_NSE_EGG_CASE") => Some(Self::EggCase),
            (Self::Ball, "MN_LAMP_GALLERY_CACHE") => Some(Self::Candy),
            (prop, _) => Some(prop),
        }
    }

    /// Stable model source for the corresponding 3D prop.
    pub fn source(self) -> &'static str {
        match self {
            Self::Ball => "poke_ball",
            Self::CityNote => "paper",
            Self::Kite => "mn_blue_kite",
            Self::Net => "mn_survey_net",
            Self::NorthCord => "mn_north_cord",
            Self::EastCord => "mn_east_cord",
            Self::MeterCase => "mn_meter_case",
            Self::EggCase => "mn_egg_case",
            Self::Candy => "mn_rare_candy",
        }
    }

    /// Resolve only the original Minnesota models. Balls and notes keep
    /// their existing 3D models and placement rules.
    pub fn from_source(source: &str) -> Option<Self> {
        [
            Self::Kite, Self::Net, Self::NorthCord, Self::EastCord,
            Self::MeterCase, Self::EggCase, Self::Candy,
        ]
        .into_iter()
        .find(|prop| prop.source() == source)
    }

    /// Return the transparent, unlit field frame shared by the graphical
    /// and painted clients. Each row is centered on the interaction square.
    pub fn pixels(self) -> [Option<[u8; 3]>; 256] {
        let ink = [49, 35, 54];
        let white = [255, 251, 231];
        let gold = [255, 199, 73];
        let (top, colors, rows): (usize, [[u8; 3]; 5], &[&str]) = match self {
            Self::Ball => (5, [ink, [247, 65, 49], [156, 173, 194], white, [165, 41, 58]], &[
                "...000...",
                ".0011100.",
                ".0311110.",
                "013111140",
                "041000440",
                "000030000",
                ".0333320.",
                ".0022200.",
                "...000...",
            ]),
            // A half-tile sticky note with a turned corner. Both discoveries
            // share the exact same ink marks and silhouette.
            Self::CityNote => (6, [ink, [255, 232, 123], [80, 75, 125], white, [225, 154, 61]], &[
                "000000..",
                "0333400.",
                "01114330",
                "01222110",
                "01111110",
                "01221110",
                "01444440",
                "00000000",
            ]),
            Self::Kite => (1, [ink, [30, 105, 211], [69, 206, 255], white, gold], &[
                ".....0.......",
                "....030......",
                "...02310.....",
                "..0223110....",
                ".022231110...",
                "03333333330..",
                ".011132220...",
                "..0113220....",
                "...01320.....",
                "....030......",
                ".....0...0.0.",
                ".....0..04340",
                "....040000.0.",
                "....030......",
            ]),
            Self::Net => (3, [ink, [245, 103, 29], [96, 128, 137], white, gold], &[
                ".00..00..00..",
                "041004100410.",
                "0113311331100",
                ".002.00.200.0",
                ".0.20..02.0.0",
                ".020.20.020.0",
                ".02.20.20.20.",
                "..020.20.20..",
                "..0.202020...",
                "...002020....",
                ".....000.....",
            ]),
            Self::NorthCord | Self::EastCord => {
                let ribbon = if self == Self::NorthCord { [228, 72, 62] } else { [34, 177, 184] };
                (2, [ink, ribbon, [148, 80, 46], white, gold], &[
                    "...000.......",
                    "...040000000.",
                    "...04111110..",
                    "...0211310...",
                    "...02111110..",
                    "...040000000.",
                    "...030.......",
                    "..03330000...",
                    "...04043340..",
                    "...02040040..",
                    "...02043340..",
                    "...0.00000...",
                ])
            }
            Self::MeterCase => (4, [ink, [99, 123, 158], [49, 64, 95], white, gold], &[
                ".....00000.....",
                ".....0...0.....",
                "...000000000...",
                "..01333331110..",
                "..01144444110..",
                ".0111111111110.",
                ".0000004000000.",
                ".0211114111120.",
                "..02222222220..",
                "...000000000...",
            ]),
            Self::EggCase => (1, [ink, [57, 172, 146], [31, 88, 86], white, gold], &[
                "......000......",
                ".....03330.....",
                "....0333340....",
                "....0344340....",
                "...033443330...",
                "...043333440...",
                "..00333433400..",
                ".0120334330210.",
                ".0112000002110.",
                ".0311111111120.",
                ".0211114111120.",
                "..02222222220..",
                "...000000000...",
            ]),
            Self::Candy => (6, [ink, [71, 112, 226], [106, 217, 253], white, gold], &[
                ".....000.....",
                "00..02310..00",
                "0200232110020",
                "0310211110130",
                "0200111110020",
                "00..01110..00",
                ".....000.....",
            ]),
        };
        let mut frame = [None; 256];
        for (y, row) in rows.iter().enumerate() {
            let start = (top + y) * 16 + (16 - row.len()) / 2;
            for (x, pixel) in row.bytes().enumerate() {
                if pixel != b'.' {
                    frame[start + x] = Some(colors[usize::from(pixel - b'0')]);
                }
            }
        }
        frame
    }
}
