//! Pocket emblems drawn at native resolution. Spaces leave the underlying
//! command panel visible, including through the center of the disc.
use super::{CORAL, EDGE, GOLD, MINT, PAPER, Panel, SKY, SUN};

const POCKETS: [[&str; 23]; 4] = [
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
];

pub(super) fn icon(panel: &mut Panel, x: usize, y: usize, index: usize) {
    let Some(rows) = POCKETS.get(index) else {
        return;
    };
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
            icon(&mut panel, 0, 0, index);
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
