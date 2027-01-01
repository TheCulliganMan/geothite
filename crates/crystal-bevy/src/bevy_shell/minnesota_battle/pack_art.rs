//! Pocket emblems drawn at native resolution. Spaces leave the underlying
//! command panel visible, including through the center of the disc.
use crystal_core::northstar::berries::Berry;
use crystal_core::northstar::pies::Pie;

use super::super::northstar_shop;
use super::{CORAL, EDGE, GOLD, Ink, LAKE, MINT, PAPER, Panel, SKY, SUN};

/// A bottle, ball, key and disc keep the other pockets identifiable while
/// scrolling. The raised tab and dark glyph mark the selection in grayscale.
pub(super) fn tabs(panel: &mut Panel, selected: usize, accent: Ink, pail: bool) {
    let icons = [
        [28, 8, 62, 34, 42, 34, 62],
        [28, 62, 119, 8, 99, 34, 28],
        [14, 17, 21, 17, 46, 48, 104],
        [28, 54, 99, 107, 99, 54, 28],
        [34, 20, 54, 127, 119, 62, 28],
        [18, 36, 18, 62, 127, 34, 62],
    ];
    let count = if pail { 6 } else { 4 };
    for (i, shape) in icons.into_iter().take(count).enumerate() {
        let x = 157 - (count - i) * 13;
        let active = i == selected;
        let face = if active { accent } else { LAKE };
        let top = if active { 1 } else { 3 };
        panel.rect(x + 1, top, 10, 15 - top, face);
        panel.rect(x, top + 1, 12, 14 - top, face);
        if active {
            panel.rect(x + 1, top, 10, 1, PAPER);
            panel.rect(x, 15, 12, 1, accent);
        }
        for (dy, bits) in shape.into_iter().enumerate() {
            for dx in 0..7 {
                if bits & (64 >> dx) != 0 {
                    panel.rect(
                        x + 2 + dx,
                        top + 2 + dy,
                        1,
                        1,
                        if active { EDGE } else { PAPER },
                    );
                }
            }
        }
    }
}

const POCKETS: [[&str; 23]; 6] = [
    // Items
    [
        "          #####",
        "         #wssgo#",
        "         #gogoo#",
        "        #########",
        "     w  #wllmmbb#",
        "    wsw ###bbab##",
        "     w   #wlbbb#     s",
        "       ##wlbbblb##  sws",
        "      #wwllbbllbbb#  s",
        "     #wllbbbbbllbbb#",
        "    #wlbbmmmmllllbbt#",
        "    #wlmmllmmmmmmmat#",
        "   #wlmmmmaagoammmmat#",
        "   #wmwmmmaogoaaaaaat#",
        "   #wmwmaaoosgoaaatat#",
        "   #wmmaaggwwwggaattb#",
        "   #wmaaaaogsooaatabb#",
        "   #bmaaaataogaattabb#",
        "    #bmaattttttttabb#",
        "    #bbmaaattttaabbt#",
        "     #bbllllmmmbbbt#",
        "      ##bbbbbtttt##",
        "        #########",
    ],
    // Balls
    [
        "",
        "          #####",
        "       ###rrrrr###",
        "      #rrsssrrrrrr#",
        "     #rssrrrrcccccc#",
        "    #rswwrrccccccccc#",
        "   #rswwrrccccccccccd#",
        "   #swrrrccccccccccdd#",
        "  #rsrrrcccccccccddd###",
        "  #rrrrccccc########wl#",
        "  #rrcccccd#sgggg#wwll#",
        "  #rcccd###swwwwwg#wlb#",
        "  #ccd##ll#gw#mm#g##lb#",
        "  #d##llww#gw#wm#g##lb#",
        "  ##wwwwww#gw#ma#g##lb#",
        "   #wwwwwl#gswwssg#bb#",
        "   #lwwwlll#ggggo#lbb#",
        "    #bllllll#####bbt#",
        "     #bbbbbbbbbbbtt#",
        "      #bbbbbbbbttt#",
        "       ###ttttt###",
        "          #####",
        "",
    ],
    // Key items
    [
        "               #####",
        "             ##wssgg##",
        "      s     #wsgggggoo#",
        "      w    #wsgg###gggo#",
        "    swwws  #wsg#lmm#sgo#",
        "          #wsg#lwmma#go#",
        "      s   #wsg#mmmaa#go#",
        "           #gs#maata#go#",
        "         ###gsog###ggo#",
        "        #wswsgggggggoo#",
        "         #ggooogoggoo#",
        "        #wsog#######",
        "       #wsggo#",
        "      #wsggo#     g",
        "     #wsggo###   gwg",
        "    #wsggo#wsg#   g",
        "   #wsggoggggo#",
        "  #wsggo#oggo#",
        " #wsggo# ###",
        " #sggoggo#",
        "  #ooggoo#",
        "   ##ogo#",
        "     ###",
    ],
    // TM/HM
    [
        "         #######",
        "       ##wwllllb##",
        "     ##wwwwmmlbbpp##",
        "    #wllsswmmbbppppb#",
        "   #wllswswmmbbpppvvl#",
        "   #wlsswsswmbbppvvvl#",
        "  #wlswwwwwwmbbppvvvcl#",
        "  #wlssswsswmbppvvvrrl#",
        " #wlsssswssl###vvrrrrrl#",
        " #wlwwwwww##llb##rrrrsl#",
        " #wlmmmmm#bbllbbb#ssssl#",
        " #wlbbbbb#lb   bt#wwwwl#",
        " #wlppppp#btttttt#llllb#",
        " #llpppvvv##bmm##mmmmbb#",
        " #blpvvvrrrl###bbbbbbbb#",
        "  #blvvrrrrwlmbbppppbb#",
        "  #blvrrrsswlmbbppppbb#",
        "   #blrsswwllmbbpppbb#",
        "   #bllswwlllmbbpppbb#",
        "    #bllwwllmmbbppbb#",
        "     ##bllllmmbbbb##",
        "       ##bbbbbbb##",
        "         #######",
    ],
    // Berries with a pair of leaves.
    [
        "      ###        ####",
        "     #mm##    ###mmm#",
        "     #mamm#  #mmmaa#",
        "     #mmamm##mmmaa#",
        "      #mmma#mmaaa#",
        "       ##aa#aaa##",
        "    #######o#######",
        "   #lbpppp#o#rrccc#",
        "  #bwbbpptt#rwwrccc#",
        " #bwwbbppp#rwrcccrcd#",
        " #bbbbbppp#rrcccrccd#",
        " #bbbppptt#rccccccdd#",
        " #pppppt#####cccdddd#",
        "  #ppt#lbpppp##dddd#",
        "   ###bwwbbpppt####",
        "     #bwwbbpppt#",
        "     #bbbbbpppt#",
        "     #bbbpppptt#",
        "      #bpppptt#",
        "      #ppppttt#",
        "       #ttttt#",
        "        #####",
        "",
    ],
    // Steam, golden lattice, crimped rim and a shallow fluted tin.
    [
        "            l",
        "      l    w      l",
        "     w      w    w",
        "      w      l    w",
        "       ### ### ###",
        "    ###wss#wsw#sgg###",
        "  ##wssgoosgggsoogssg##",
        "  #wsggaaajsgsjaaaoggo#",
        " #wgogsjajsgjgsjajsgogo#",
        " #sgajgsjsgjajgsjsgjago#",
        "#wghaajgsgjhaajgsgjhaago#",
        "#sgaaajsgsjaaajsgsjaaago#",
        "#gojajsgjgsjajsgjgsjajjo#",
        "#sgsjsgjajgsjsgjajgsjsgo#",
        "#wsgsgjhaajgsgjhaajgsggo#",
        "#oggssjaaajsgsjaaajsgogo#",
        " #ggwgggojagggajoggsggo#",
        " #ooggswgggggggggwsggoo#",
        "  #tkoogggwssswgggookt#",
        "  #blttkkkoooookkkttbt#",
        "   #bltbbltbbtbbltttt#",
        "    ##tttbttbttbttt##",
        "      #############",
    ],
];

pub(super) fn icon(panel: &mut Panel, x: usize, y: usize, index: usize, item: Option<&str>) {
    let Some(rows) = POCKETS.get(index) else {
        return;
    };
    let [glint, filling, shadow] = item.and_then(Pie::from_item)
        .map_or_else(|| Berry::Blueberry.colors(), northstar_shop::pie_inks);
    for (dy, row) in rows.iter().enumerate() {
        for (dx, pixel) in row.bytes().enumerate() {
            let ink = match pixel {
                b'#' => EDGE,
                b'w' => PAPER,
                b's' => SUN,
                b'g' => GOLD,
                b'o' => [194, 110, 47],
                b'r' => CORAL,
                b'c' => [232, 66, 85],
                b'd' => [157, 51, 89],
                b'm' => MINT,
                b'a' if index == 5 => filling,
                b'h' => glint,
                b'j' => shadow,
                b'k' => [122, 53, 37],
                b'a' => [33, 157, 157],
                b'l' => [192, 243, 246],
                b'b' => SKY,
                b't' => [53, 96, 155],
                b'p' => [119, 112, 215],
                b'v' => [213, 140, 225],
                _ => continue,
            };
            panel.rect(x + dx, y + dy, 1, 1, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{POCKETS, Panel, icon};

    #[test]
    fn each_emblem_fits_its_pocket_and_uses_known_inks() {
        for (index, rows) in POCKETS.iter().enumerate() {
            let mut panel = Panel::new(25, 24);
            icon(&mut panel, 0, 0, index, None);
            for (y, row) in rows.iter().enumerate() {
                assert!(row.len() <= panel.width);
                for (x, pixel) in row.bytes().enumerate() {
                    let alpha = panel.pixels[(y * panel.width + x) * 4 + 3];
                    assert_eq!(alpha == 255, pixel != b' ', "pocket {index} at {x},{y}");
                }
            }
        }
    }
}
