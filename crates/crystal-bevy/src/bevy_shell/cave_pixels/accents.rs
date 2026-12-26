//! Original wall drawings. The shared ink ramp lets a formation reflect
//! the local light of its room. All coordinates are pixels within one block.
use super::style::Motif;
use super::{Color, Style, industry, mix, seed};

const PRISM: &[&str] = &[
    "            *          ",
    "           *+*         ",
    "          *++o*        ",
    "         *++oo*        ",
    "        *++ooo*        ",
    "    .   *+ooox*     +  ",
    "   .+.  *++xxo*    +o+ ",
    "   .++. *+oxxo*   +oo+ ",
    "   .oo+.*+ooxo*  +oox. ",
    "   .xoo+*+ooxx* +ooxx. ",
    "    .xo+*+oxxx*+ooxx.  ",
    " .   .xo*+oxxx*ooxx.   ",
    ".+.  .xo*+oxxx*oxx.  + ",
    ".oo+. .o*+oxx#xxx. +o+ ",
    " .xoo+.x*oxx#xxx.+oox. ",
    "  .xxoo.xox##xx.ooxx.  ",
    "   .xxo.xx###x.xxx.    ",
    "   ##.xx.#xx#.xx##..   ",
    "  #xx####xx###xx####   ",
    " ####################  ",
];

const SHELF: &[&str] = &[
    "      ooooo            ",
    "    oo++*++oo          ",
    "  oo++++++oooox        ",
    " xoooo++oooxxxx        ",
    " +**++++++++++*        ",
    "  xoooxooxoxxx         ",
    "    #xxxx##  oooo      ",
    "     ##   oo++*++o     ",
    "         o++oo++ooo    ",
    "    oo  oooooooxxxxx   ",
    "  oo++o +*****+++++*   ",
    " +oooxox xxooxoxxxx    ",
    " *++++++* #xxx###      ",
    "  xxooxx   ##          ",
    "    ###       ooo      ",
    "      oo     o+++o     ",
    "     o++o   xooooox    ",
    "    xoooox  +***+++    ",
    "    *++++*   xoxx#     ",
    "     xxxx     ##       ",
];

const LANTERN: &[&str] = &[
    "    #x#    ",
    "    #o#    ",
    "   #x#x#   ",
    "   #x#x#   ",
    "    #o#    ",
    "   #xox#   ",
    "  #xooo##  ",
    " #xo+++xx# ",
    "#xooooooxx#",
    "###########",
    " #o+++++o# ",
    " #xo++*ox# ",
    " #x+++++x# ",
    " #x++*++x# ",
    " #x+***+x# ",
    " #xo+*+ox# ",
    " #xooooox# ",
    " #x#####x# ",
    "#xo++++oxx#",
    " ######### ",
    "   #xxx#   ",
    "    ###    ",
];

const SHELL: &[&str] = &[
    "       xxxoooooxx       ",
    "     xx++x++*++x+ox     ",
    "   xx++ooxoooooxo++x    ",
    "  x++xoo+******+ox++x   ",
    "  xooox+ooxxxxo++oo+ox  ",
    " x+xoo+ox+++++xxo+oxoox ",
    " xooo+oo+oxxx+oxxoxooox ",
    " x+oo+x+ox+*+xoo#oxxox  ",
    " xoxx+x+oxxx+xxo#xxox   ",
    " xooo+xo+x+++xooxxox    ",
    "  xooo+xxoooxxxxooox    ",
    "  xxoxoo+xxxxoo+xoox    ",
    "   xxoooo++++ooxoo+ox   ",
    "     xxooxooxooxo++x    ",
    "       xxoooo+oooxx     ",
    "         xxxxxxxx       ",
];

const FOUNTAIN: &[&str] = &[
    "          +*+          ",
    "      +  +***+  +      ",
    "     +*+  +*+  +*+     ",
    "     +**+ +*+ +**+     ",
    " ++   +*+ +*+ +*+   ++ ",
    "+**+  +*+ +*+ +*+  +**+",
    " +**+  +*+o+o+*+  +**+ ",
    "  +**+ +*+o+o+*+ +**+  ",
    "   +**+o+oo+oo+o+**+   ",
    "    +oooo+++++oooo+    ",
    "     ooo+****+ooo      ",
    "      xo+ooooo+ox      ",
    "        xxxxxxx        ",
];

const GEODE: &[&str] = &[
    "        xxxxoxxx        ",
    "      xxo+++++ooxx      ",
    "    xoo++o*oo*oo+oxx    ",
    "   xo+o**+o++o+*oo+ox   ",
    "  xo+*+oo++**+oo*+ooxx  ",
    "  xoo+ooox+o+oxoo++oox  ",
    " xo+o+ooxx#x#xxo+*+ooxx ",
    " xoo*+xx#######xxo*+oox ",
    " xo+ooox##xxx###xoo+oox ",
    " xo**+xx##xxo###x++*oox ",
    " xoo+oxx###x####xoo+oox ",
    " xoo++oxx######xxo*+oox ",
    "  xo*++ooxx#xxxoo+*oox  ",
    "  xoo+o*+oo+o+*++oooxx  ",
    "   xoo++o+**++oo++oxx   ",
    "    xxoo+oooo*oooxxx    ",
    "      xxxoooooxxxx      ",
    "        xxxxxxx         ",
];

const CAPS: &[&str] = &[
    "         oooo        ",
    "       oo+**+oo      ",
    "      o+++oo+++o     ",
    "     o++++++++++o    ",
    "    x++oo++++oo++x   ",
    "    x+oooo++oooo+x   ",
    "    xooooxxxxoooox   ",
    "     xxxxxxxxxxxx    ",
    "       ##+oo##       ",
    "        #+ox#   oo   ",
    "       #+oox#  o++o  ",
    "  ooo  #+ox#  o++++o ",
    " o+*+o #oox#  xoooxx ",
    "o+++++oxoxx#   #ox#  ",
    "xxoooxxoxxx#  #ox#   ",
    "  #ox#xxxx##  #ox#   ",
    "  #ox#####x###xx#    ",
    "   ###########       ",
];

// A broken shelf with a reflected edge. In the frozen caves the entire
// formation hangs from the ceiling, including the exposed root of the ice.
const SHELF_ROCK: &[&str] = &[
    "      ..++++..    ..+.       ",
    "  ...++++oooo+++..++oo+..    ",
    " .++oooxxxooxoo+++ooxxoo++.  ",
    ".ooxxx##xxoxx#xooox#xx##xoo. ",
    "  xx##x..xx##xxxxxx###xx##x  ",
    "   ##.oox###.ox####..oxx##   ",
    "     xx##  xoxxxx##xxx##     ",
    "       #    ###xx  ##        ",
    "               #             ",
];

pub(super) struct Accent {
    gx: i32,
    gy: i32,
    sprite: &'static [&'static str],
    machine: bool,
}

impl Accent {
    pub(super) fn covers_inlay(&self) -> bool {
        self.machine || self.sprite == SHELL
    }

    pub(super) fn at(style: Style, gx: i32, gy: i32, block: u16, open_south: bool) -> Option<Self> {
        let machine = industry::site(style.map, gx, gy);
        // These lower galleries have authored geological clusters and old
        // fittings rather than a repeated random decorative crystal per wall.
        let deep = matches!(style.map, "MnR10CaveB1F" | "MnR13CaveB1F" | "MnR17CaveB1F");
        let deep_formation = match (style.map, gx, gy) {
            ("MnR10CaveB1F", 5, 3 | 7)
            | ("MnR10CaveB1F", 10, 2 | 8)
            | ("MnR10CaveB1F", 18, 5 | 8) => true,
            ("MnR13CaveB1F", 2, 1 | 7)
            | ("MnR13CaveB1F", 7, 0)
            | ("MnR13CaveB1F", 11, 2 | 7)
            | ("MnR13CaveB1F", 5, 9)
            | ("MnR13CaveB1F", 16, 5) => true,
            ("MnR17CaveB1F", 3, 0)
            | ("MnR17CaveB1F", 7, 4 | 7)
            | ("MnR17CaveB1F", 11, 3 | 8)
            | ("MnR17CaveB1F", 16, 8)
            | ("MnR17CaveB1F", 14, 11) => true,
            _ => false,
        };
        if deep && !machine && !deep_formation {
            return None;
        }

        let mounted = match style.map {
            "MnIronSump" => block == 0x55,
            "MnIronHaulage" | "MnIronPumpGallery" => block == 0x65,
            "MnIronVentilation" => block == 0x4f,
            "MnIronDrillCore" => block == 0x56,
            "MnR05RockCut" => block == 0x67,
            _ if style.motif == Motif::Frost => block == 0x49,
            _ => matches!(block, 0x5f..=0x62),
        };
        let landmark = (style.map == "MnR01Cave1F" && block == 0x68)
            || matches!(
                (style.map, gx, gy),
                ("MnInnerBasin", 7 | 13, 5)
                    | ("MnDriftlessLampGallery", 8, 0)
                    | ("MnR01Cave1F", 9, 1)
            );
        if !machine
            && !mounted
            && !landmark
            && !deep_formation
            && (!open_south || seed(gx, gy) % 4 != 0)
        {
            return None;
        }
        let variation = seed(gx, gy);
        let sprite = match style.motif {
            Motif::Basin if deep_formation => SHELF,
            Motif::Calcite if deep_formation => PRISM,
            Motif::Ore if deep_formation => GEODE,
            Motif::Basin if landmark => FOUNTAIN,
            _ if landmark => SHELL,
            Motif::Lamps => LANTERN,
            Motif::Mushrooms if variation % 3 == 0 => CAPS,
            Motif::Mushrooms => SHELF,
            Motif::Agate | Motif::Ore if variation % 3 != 0 => GEODE,
            Motif::Calcite if variation % 5 == 0 => GEODE,
            _ => PRISM,
        };
        Some(Self {
            gx,
            gy,
            sprite,
            machine,
        })
    }

    pub(super) fn pixel(&self, style: Style, x: i32, y: i32, background: Color) -> Color {
        if self.machine
            && let Some(c) = industry::accent(style.map, self.gx, self.gy, x, y)
        {
            return c;
        }
        let dx = x - 16;
        let dy = y - 15;
        let radius = dx * dx + dy * dy;
        let halo = if self.machine { 3 } else { 11 };
        let glow = mix(background, style.glow, halo * (225 - radius).max(0) / 225);
        if self.machine {
            return glow;
        }
        let variation = seed(self.gx, self.gy);
        let x = if variation % 2 == 0 { 31 - x } else { x };
        // The lamp hangs from the rock above it, with a small cast
        // shadow alongside each link.
        if y < 8 && style.motif == Motif::Lamps && self.sprite == LANTERN {
            match x {
                14 | 16 => return style.shadow,
                15 => {
                    return if y % 3 == 0 {
                        style.rock
                    } else {
                        mix(style.rock, style.sun, 12)
                    };
                }
                _ => {}
            }
        }
        let y = if style.motif == Motif::Frost {
            30 - y
        } else {
            y
        } + variation % 5
            - 2;
        let glow = if style.motif == Motif::Lamps && self.sprite == LANTERN {
            match (x, y) {
                (6..=25, 2) => mix(style.rock, style.sun, 6),
                (5..=26, 3..=4) => style.rock,
                (6..=25, 5) | (7 | 24, 6..=8) => style.shadow,
                _ => glow,
            }
        } else {
            let top = 12 + self.sprite.len() as i32 / 2;
            let mark = SHELF_ROCK
                .get((y - top) as usize)
                .and_then(|line| line.as_bytes().get((x - 2) as usize));
            match mark {
                Some(b'+') => mix(style.rock, style.glow, 16),
                Some(b'.') => mix(style.rock, style.glow, 8),
                Some(b'o') => style.rock,
                Some(b'x') => mix(style.shadow, style.rock, 13),
                Some(b'#') => mix(style.shadow, [0; 3], 9),
                _ => glow,
            }
        };
        if matches!(
            style.motif,
            Motif::Calcite | Motif::Agate | Motif::Frost | Motif::Mushrooms
        ) && (matches!((x, y), (3, 7..=9) | (2..=4, 8) | (25, 4)) && variation % 3 != 0
            || matches!((x, y), (26, 18..=20) | (25..=27, 19) | (4, 23)) && variation % 3 == 0)
        {
            return mix(style.glow, [255; 3], 17);
        }
        let row = y - (30 - self.sprite.len() as i32) / 2;
        let Some(line) = self.sprite.get(row as usize) else {
            return glow;
        };
        let offset = (32 - self.sprite[0].len() as i32) / 2;
        match line.as_bytes().get((x - offset) as usize) {
            Some(b'#') => mix(style.shadow, [0; 3], 12),
            Some(b'x') => mix(style.shadow, style.glow, 11),
            Some(b'o') => mix(style.rock, style.glow, 21),
            Some(b'+') => style.glow,
            Some(b'*') => mix(style.glow, [255, 255, 229], 26),
            _ => glow,
        }
    }
}
