//! Original ranger field details on the same full-sized anime faces and
//! animation skeleton as the player. No reduced 16px tactical miniatures.
use super::{Canvas, Design, Facing};
pub(super) fn draw(art:&mut Canvas,d:&Design,f:Facing) {
    use Facing::{Front,Back,Profile};
    match d.source {
        "mn_var_field_ranger" => {
            // Older trail ranger: moss cap, small gold trail pin, canvas map.
            match f {
                Front => {
                    art.layer(5,2,&["zvggvz",".zCCz."]);
                    art.layer(5,10,&["zgwncz","cczzcc"]);
                }
                Back => art.layer(5,10,&["zzggzz","czZZzc"]),
                Profile => art.layer(5,10,&["zzwz","czCc"]),
            }
        }
        "mn_var_field_ranger_wardrobe_beck" => {
            // Beck is a young woman with braided brown hair below a tan
            // brim, not another copy of the older male trail keeper.
            match f {
                Front => {
                    art.layer(3,2,&[".ZZzzzzZZ.","zZzzggzzZz"]);
                    art.layer(0,7,&[".#h..........h#.",".#H..........H#.",".#h..........h#.","..#..........#.."]);
                    art.layer(4,10,&["vz..zv",".CzzC."]);
                }
                Back => {
                    art.layer(3,2,&[".ZZzzzzZZ.","zZzzggzzZz"]);
                    art.layer(3,7,&[".ihi..ihi.","..hH..Hh..","..Hh..hH.."]);
                    art.layer(5,10,&["zzggzz","czZZzc"]);
                }
                Profile => {
                    art.layer(2,2,&[".ZZzzzzZZ.","zZzzggzzZz"]);
                    art.layer(10,7,&[".hH","hH#",".H#","..H"]);
                    art.layer(6,10,&["zzwz","czCc"]);
                }
            }
        }
        "mn_var_wildlife_ranger" => {
            // Darker skin, sage cap, muted ochre shoulder patch and a
            // lighter insulated vest. Keep the two pupils and nose.
            match f {
                Front => {
                    art.layer(4,2,&["vvvzzvvc",".cccggcc"]);
                    art.layer(4,10,&["zvwwvz","cvzzvc"]);
                }
                Back => art.layer(4,10,&["CvggvC",".zzzz."]),
                Profile => art.layer(4,10,&["vwwz","vzCc"]),
            }
        }
        "mn_var_park_ranger" | "mn_var_river_warden_wardrobe_noah" => {
            // Broad felt ranger hat in actual coat tones, not an unrelated
            // bright-white alpine costume. Leave the small dark brim.
            for row in &mut art.0[..5] {
                for ink in row {
                    *ink=match *ink {b'w'=>b'v',b'q'=>b'C',b'y'=>b'Z',other=>other};
                }
            }
            match f {
                Front => art.layer(5,10,&["zgg.cc","cczzcc"]),
                Back => art.layer(5,10,&["ccggcc","czzzzc"]),
                Profile => art.layer(5,10,&["g.vz","cczC"]),
            }
        }
        "mn_var_backcountry_guide" => {
            // Field travel jacket with actual braids and rust neckerchief.
            match f {
                Front => {
                    art.layer(2,8,&["hH........Hh",".H........H."]);
                    art.layer(5,10,&["czaazc","czggzc"]);
                }
                Back => art.layer(5,10,&["zaaazz","czggzc"]),
                Profile => art.layer(5,10,&["aazc","czCc"]),
            }
        }
        "mn_var_river_warden" => {
            // Teal flotation vest, separate cream fastening and collar.
            match f {
                Front => art.layer(5,10,&["ta##at","aaggaa"]),
                Back => art.layer(5,10,&["aaggaa","azzzza"]),
                Profile => art.layer(5,10,&["tgac","aaCc"]),
            }
        }
        source if source.starts_with("mn_duty_ranger_") => {
            // Real local post ranger palette, a visible trail badge on the
            // upper jacket, and a layered tan collar. No oversized prop.
            match f {
                Front => art.layer(5,10,&["zg..vz","cvzzvc"]),
                Back => art.layer(5,10,&["vczgzc","cczzcc"]),
                Profile => art.layer(5,10,&["gvzc","czzC"]),
            }
        }
        _=>{}
    }
}
