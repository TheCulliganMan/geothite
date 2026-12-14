//! Outdoor returns. The two rails of a surface ladder meet the ground
//! at different depths. At south-facing cuts the light falls directly
//! over the wall lip and breaks into flecks across the approach.
use crystal_runtime::CrystalRuntime;

use super::{Color, Site, Style, mix};

const LADDER: [&[u8; 28]; 24] = [
    b"          . .  . .          ",
    b"       .  : . : .   .       ",
    b"     .  : YY: ..: .   .     ",
    b"       :.YWWY:. :  .        ",
    b"    . : YWa#WW:. .:  .      ",
    b"   .  .:YWb#wWWY: Y: :.     ",
    b"   .  .:YWb#ddwWWYYWY:.  .  ",
    b"    .: :YWb#dddwW#Wa#:. .   ",
    b"  .:*Y::YWbWW#ddd#Ya#::.* . ",
    b"  . *o::YWb#wWW#d#Ya#s:  .  ",
    b"   . s :YYb#ddwWW#Ya#ss .   ",
    b" .  . :.#Yb#dddwW#Ya#sSSs   ",
    b"  .  . .#YbWW#ddd#Ya#ssSSs  ",
    b"   : . s#Yb#wWW#d#Ya#sSsSs  ",
    b"    . ss#Yb#ddwWW#Ya#SSss   ",
    b"    . sS#Yb#dddwW#Ya#SSs    ",
    b"  .:  sS#YbYY#ddd#Ya#Ss .   ",
    b"   .**+s###SwYY#d#Ya#ss     ",
    b"    +oosSSSSSSwYY#Ya#s  .   ",
    b"     ss ssssSSSSw###Ss+o    ",
    b"      .      sssSSSss ss    ",
    b"         . +*o . .  .       ",
    b"           ss    .          ",
    b"              .             ",
];

const SOUTH: [&[u8; 16]; 24] = [
    b"    . :.  .   . ",
    b"  . . .: . . .  ",
    b"   :..: .: . .: ",
    b" . .:. .:..: :. ",
    b" ..:.:.::...:.:.",
    b".:..::::.:::.:::",
    b"...::+:::::+::..",
    b".::+::+:++::+:::",
    b"::+::+++:+++:+::",
    b"::++:+*++*++++::",
    b"+++*+++*++*++*++",
    b"++*++**+**+**+++",
    b"+**+**Y**Y**+**+",
    b"**Y**Y*YY*Y**Y**",
    b"*Y*YY*YYYY*YY*Y*",
    b"YYWYYWYYWYYWYYWY",
    b"#WWWWWWWWWWWWWW#",
    b"#YWWWWWWWWWWWWY#",
    b"x#WWWWWWWWWWWW#x",
    b"o#YWWWWWWWWWWY#o",
    b"ox#WWWWWWWWWW#xo",
    b"xx#YWWWWWWWWY#xx",
    b"#xx#YWWWWWWY#xx#",
    b"##ox#YYYYYY#ox##",
];

pub(super) struct Ladder {
    x: i32,
    y: i32,
    block: u16,
}

// Only the route back to the surface catches daylight. The same ladder blocks
// also lead to lower floors, and some floor warps are arrival markers.
pub(super) fn surface_ladders(runtime: &CrystalRuntime, style: Style, sheet: &str) -> Vec<Ladder> {
    let data = runtime.data();
    let (Some(room), Some(bank)) = (data.maps.get(style.map), data.tilesets.get(sheet)) else {
        return Vec::new();
    };
    room.events
        .warps
        .iter()
        .filter_map(|warp| {
            let key = &warp.target_map_constant;
            let target = data
                .maps
                .get(key)
                .or_else(|| data.maps.get(&data.runtime_map_metadata.get(key)?.name))?;
            if !matches!(
                target.attributes.environment.as_deref(),
                Some("ROUTE" | "TOWN")
            ) {
                return None;
            }
            let (x, y) = (usize::from(warp.x), usize::from(warp.y));
            let block = room
                .blocks
                .get(y / 2 * usize::from(room.attributes.width) + x / 2)?;
            let cells = bank.collision.get(&format!("{block:02x}"))?;
            (cells.get(y % 2 * 2 + x % 2)? == "LADDER").then_some(Ladder {
                x: i32::from(warp.x) * 16 - 6,
                y: i32::from(warp.y) * 16 - 4,
                block: *block,
            })
        })
        .collect()
}

impl Ladder {
    pub(super) fn paint(&self, style: Style, site: Site, pixels: &mut [Color; 64]) {
        let (left, top) = (site.x * 8 - self.x, site.y * 8 - self.y);
        if !(-7..28).contains(&left) || !(-7..24).contains(&top) {
            return;
        }
        let on_ladder = (6..22).contains(&left) && (4..20).contains(&top);
        if on_ladder && site.block != self.block {
            return;
        }
        for (i, color) in pixels.iter_mut().enumerate() {
            let x = left + (i % 8) as i32;
            let y = top + (i / 8) as i32;
            if let Some(&ink) = LADDER.get(y as usize).and_then(|row| row.get(x as usize)) {
                // Replace the flat hatch only inside its own square. Spill a
                // little light and contact shadow over the adjoining floor.
                let base = if on_ladder { style.ground } else { *color };
                let dx = x - 13;
                let dy = y - 10;
                let light = (21 - (dx * dx + 2 * dy * dy) / 8).max(0);
                *color = pigment(style, ink, mix(base, [255, 245, 181], light));
            }
        }
    }
}

pub(super) fn descent(style: Style, x: i32, y: i32, ground: Color) -> Color {
    pigment(style, SOUTH[y as usize][x as usize], ground)
}

fn pigment(s: Style, ink: u8, ground: Color) -> Color {
    match ink {
        b'#' => s.shadow,
        b'x' => s.rock,
        b'o' => mix(s.rock, s.ground, 18),
        b'S' => mix(ground, s.shadow, 23),
        b's' => mix(ground, s.rock, 14),
        b'd' => mix(s.shadow, s.rock, 11),
        b'b' => [136, 66, 44],
        b'a' => [198, 102, 45],
        b'w' => [195, 118, 55],
        b'.' => mix(ground, s.sun, 7),
        b':' => mix(ground, s.sun, 14),
        b'+' => mix(ground, s.sun, 22),
        b'*' => s.sun,
        b'Y' => [255, 224, 123],
        b'W' => [255, 253, 211],
        _ => ground,
    }
}
