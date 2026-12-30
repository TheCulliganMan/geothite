//! The same 22 carved, enameled and brass ornaments as the modeled trail signs.
//! One complete 16px sign per existing interaction square, including the
//! relocated Rose Walk trellis. Keep the route number legible below the motif.

use crystal_render_api::waysides;

use super::super::tileset_collision_tokens;
use super::landscape::Light;
use super::urban_signs::backing;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

struct Board {
    origin: [i32; 2],
    block: u16,
    glyphs: [u8; 4],
    colors: [Palette; 2],
    tiles: [[u8; 64]; 4],
}

pub(super) struct Signs {
    boards: Vec<Board>,
    light: Light,
    snow: bool,
}

impl Signs {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        layout: &[u8],
        snow: bool,
    ) -> Option<Self> {
        let map = source.map;
        let owner = map.map_name.as_str();
        let route = owner.strip_prefix("MnR")?.get(..2)?.parse::<usize>().ok()?;
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let mut boards = Vec::new();
        for event in &map.events.bg_events {
            let (x, y) = (i32::from(event.x), i32::from(event.y));
            let Some(name) = waysides::at(owner, x, y) else {
                continue;
            };
            let index = y / 2 * i32::from(map.attributes.width) + x / 2;
            let block = *map.blocks.get(index as usize)?;
            let quad = (y % 2 * 2 + x % 2) as usize;
            if tileset_collision_tokens(source.tileset, block)?.get(quad)? != "WALL" {
                continue;
            }
            let start = usize::from(block) * 16 + [0, 2, 8, 10][quad];
            let cells = layout.get(start..start + 6)?;
            let glyphs = [cells[0], cells[1], cells[4], cells[5]];
            if !matches!(
                glyphs,
                [0x4e, 0x4f, 0x5e, 0x5f]
                    | [0x46, 0x47, 0x56, 0x57]
                    | [0xf6, 0xf7, 0xf8, 0xf9]
                    | [0x45, 0x46, 0x55, 0x56]
            ) {
                continue;
            }
            let emblem = emblem(name)?;
            boards.push(Board {
                origin: [2 * x, 2 * y],
                block,
                glyphs,
                colors: colors(name, light, snow),
                tiles: std::array::from_fn(|i| {
                    std::array::from_fn(|n| {
                        let x = i % 2 * 8 + n % 8;
                        let y = n / 8;
                        if i < 2 {
                            ink(emblem[y][x])
                        } else {
                            plate(route, x, y)
                        }
                    })
                }),
            });
        }
        (!boards.is_empty()).then_some(Self { boards, light, snow })
    }

    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        frame: &mut BattleTransitionTile,
    ) -> bool {
        for board in &self.boards {
            let dx = x - board.origin[0];
            let dy = y - board.origin[1];
            if block != board.block || !(0..2).contains(&dx) || !(0..2).contains(&dy) {
                continue;
            }
            let i = (dy * 2 + dx) as usize;
            if glyph != board.glyphs[i] || frame.priority_from_row.is_some() {
                continue;
            }
            let ground = backing(frame.palette[0], self.light, self.snow);
            frame.indices = board.tiles[i];
            frame.palette = board.colors[dy as usize];
            frame.palette[0] = ground;
            return true;
        }
        false
    }
}

fn colors(name: &str, light: Light, snow: bool) -> [Palette; 2] {
    let (shine, enamel, shadow) = match name {
        "Trellis" | "Pitcher" | "Creel" => ([255, 180, 147], [208, 55, 86], [24, 75, 60]),
        "Vane" | "Cabin" | "Winding" | "Canoe" | "Beacon" | "Oars" => {
            ([255, 222, 149], [199, 72, 45], [68, 44, 55])
        }
        "Cone" | "DinnerBell" | "Lamp" | "Grain" | "Helm" | "Sunflower" => {
            ([255, 234, 117], [212, 125, 43], [74, 49, 46])
        }
        "Cairn" | "Snowshoes" => ([255, 232, 192], [164, 131, 110], [64, 54, 72]),
        _ => ([255, 238, 181], [68, 151, 165], [38, 56, 77]),
    };
    let window = matches!(name, "Cabin" | "Lamp" | "Beacon");
    let glint = if snow && !window { [242, 248, 255] } else { shine };
    let mut top = light.illuminate([[0; 3], glint, enamel, shadow]);
    if window && matches!(light, Light::Night) {
        top[1] = [255, 228, 129];
    }
    let brass = if snow { [183, 214, 232] } else { [209, 146, 66] };
    let base = light.illuminate([[0; 3], [255, 241, 182], brass, [24, 57, 78]]);
    [top, base]
}

fn ink(mark: u8) -> u8 {
    match mark {
        b'*' => 1,
        b'+' => 2,
        b'#' => 3,
        _ => 0,
    }
}

const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 2, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

fn plate(route: usize, x: usize, y: usize) -> u8 {
    const FRAME: [&[u8; 16]; 8] = [
        b"..#++++++++++#..",
        b".##############.",
        b".#+##########+#.",
        b".#*##########*#.",
        b".#+##########+#.",
        b".##############.",
        b"..#++######++#..",
        b"..###......###..",
    ];
    if (1..=5).contains(&y) {
        let digit = if x < 8 { route / 10 } else { route % 10 };
        let column = x as i32 - if x < 8 { 4 } else { 9 };
        if (0..3).contains(&column) && DIGITS[digit][y - 1] & (4 >> column) != 0 {
            return 1;
        }
    }
    ink(FRAME[y][x])
}

// Brass glints (*), colored enamel (+), and outlines (#) on the native ground.
fn emblem(name: &str) -> Option<[&'static [u8; 16]; 8]> {
    Some(match name {
        "DinnerBell" => [
            b"..############..",
            b".##**********##.",
            b".#++#..##..#++#.",
            b"...#..#**#..#...",
            b"...#.#**++#.#...",
            b"...#.#*+++#.#...",
            b"...##**++++##...",
            b"...####**####...",
        ],
        "Windpump" => [
            b"...###.....##...",
            b"...#**#..#*+#...",
            b"....#*+#.*+#....",
            b".....##+##......",
            b"...###.#*####...",
            b"..#**++##++**#..",
            b"..####.##.####..",
            b"......#++#......",
        ],
        "Level" => [
            b"....########....",
            b"....#++**++#....",
            b"....#*##*++#....",
            b"....#****++#....",
            b"....#*#**++#....",
            b"....#****++#....",
            b"...##*##*++##...",
            b"...##########...",
        ],
        "Trellis" => [
            b"......####......",
            b"....##*++*##....",
            b"...#*+#..#+*#...",
            b"..#++#....#++#..",
            b".#*+#......#+*#.",
            b".#++#......#++#.",
            b".##*#......#*##.",
            b"..#++#....#++#..",
        ],
        "Outlook" => [
            b"...........###..",
            b"........###*+#..",
            b".....###***++##.",
            b"...##***+++#++#.",
            b".##*+++####.##..",
            b".#++###*+#......",
            b"..##..####......",
            b".......##.......",
        ],
        "Cabin" => [
            b"......####......",
            b"....##*+++##....",
            b"...##########...",
            b"....#**#**+#....",
            b"....#*+#*++#....",
            b"..############..",
            b"..#**++**++++#..",
            b"....#.#..#.#....",
        ],
        "Oars" => [
            b".###........###.",
            b".#*+#......#*+#.",
            b".#**+#....#*++#.",
            b"..##*+#..#++##..",
            b"....##*##++#....",
            b".....##**##.....",
            b"......#++#......",
            b".....##..##.....",
        ],
        "Vane" => [
            b".......##.......",
            b"...##..##..#....",
            b".##+##.##..###..",
            b"..#**######**##.",
            b"...#********+++#",
            b"..#++######++##.",
            b".####..##..##...",
            b".......##.......",
        ],
        "Winding" => [
            b"......####......",
            b".....#*+++#.....",
            b"....#*#..#+#....",
            b"....#+#**#+#....",
            b"...#.#++++#.#...",
            b"..#...####...#..",
            b".##############.",
            b"...#++#..#++#...",
        ],
        "Lamp" => [
            b"......####......",
            b".....#+..+#.....",
            b".....######.....",
            b"....#+****+#....",
            b"...#++####++#...",
            b"....#*#**#*#....",
            b"....#*#**#*#....",
            b"...##########...",
        ],
        "Beacon" => [
            b".......##.......",
            b".....##++##.....",
            b"....########....",
            b".....#****#.....",
            b".....#*++*#.....",
            b"....########....",
            b".....#++++#.....",
            b"....#******#....",
        ],
        "Canoe" => [
            b".......##.......",
            b"......#*+#......",
            b".....#++#.......",
            b"...##.##.....##.",
            b"##.##*#######*+#",
            b"#*+*********+++#",
            b".##++++++++++##.",
            b"...##########...",
        ],
        "Creel" => [
            b"......####......",
            b"....##....##....",
            b"...#..#++#..#...",
            b"...#++#++#++#...",
            b"..#*++#**#++*#..",
            b"..############..",
            b"...#**#**#**#...",
            b"....########....",
        ],
        "Gunflint" => [
            b".......##.......",
            b"......#**#..#...",
            b"..###########...",
            b"..#++++++++**#..",
            b"...##########...",
            b"..#**++++++++#..",
            b"...###########..",
            b"...#...##.......",
        ],
        "Shelter" => [
            b"......####......",
            b"....##****##....",
            b"..##**++++++##..",
            b".##############.",
            b"...#*#....#+#...",
            b"...#*#....#+#...",
            b"...##########...",
            b"...#++#..#++#...",
        ],
        "Transit" => [
            b"...........##...",
            b"..#.#######*+#..",
            b".#*#**#****++#..",
            b"..#.#######+#...",
            b"......#++#......",
            b".....######.....",
            b"....#*+##++#....",
            b"...#++#..#++#...",
        ],
        "Helm" => [
            b"....#..##..#....",
            b".....##**##.....",
            b"....#*+##+*#....",
            b"...#+##**##+#...",
            b"...##*#++#*##...",
            b"....#*+##+*#....",
            b".....##**##.....",
            b"....#..##..#....",
        ],
        "Grain" => [
            b".......##.......",
            b"....##.**.##....",
            b"...#**#++#**#...",
            b"..#+#++**++#+#..",
            b"..#*+#*++*#+*#..",
            b"...#++#**#++#...",
            b"....##++++##....",
            b"......####......",
        ],
        "Snowshoes" => [
            b"....##....##....",
            b"...#**#..#**#...",
            b"..#*++*##*++*#..",
            b"..#*#++##++#*#..",
            b"..#++#*##*#++#..",
            b"...#*+#..#+*#...",
            b"....#+#..#+#....",
            b".....##..##.....",
        ],
        "Propeller" => [
            b".......####.....",
            b"......#***#.....",
            b"......#++#......",
            b"....###++#......",
            b"..##**#**####...",
            b"..#*++#++#+++#..",
            b"..####.##*+++#..",
            b".........####...",
        ],
        "Cone" => [
            b".......##.......",
            b"......#**#......",
            b".....#*+++#.....",
            b"....#*+#*++#....",
            b"....#+*++*+#....",
            b".....#++#+#.....",
            b"......#++#......",
            b".......##.......",
        ],
        "Pitcher" => [
            b".....####.......",
            b"....#**++#......",
            b".....##+#.##....",
            b"....####.#**#...",
            b"...#**++###.#...",
            b"....#*++#..+....",
            b".....#*+#.##....",
            b"......####......",
        ],
        "Sunflower" => [
            b".......##.......",
            b"....###**###....",
            b"....#**++**#....",
            b"...#**+##+**#...",
            b"...#*++##++*#...",
            b"....#**++**#....",
            b"....###**###....",
            b".......##.......",
        ],
        "Cairn" => [
            b"......###.......",
            b".....#**+#......",
            b"....#######.....",
            b"...#**+++++#....",
            b"....#######.....",
            b"..##***++++##...",
            b".#**++++#+++++#.",
            b".##############.",
        ],
        _ => return None,
    })
}
