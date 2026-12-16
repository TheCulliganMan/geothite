//! One-off field drawings. The caller owns timing and choice of pose.

use super::{Canvas, Direction, PlayerAppearance, Pose, Travel};

/// Poses for the on-foot field lead. All use the selected outfit and palette.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldGesture {
    CutWindup,
    CutSweep,
    CutFollow,
    SmashLift,
    SmashDrop,
    SmashBrace,
    CollectReach,
    CollectLift,
    CollectStow,
}

impl PlayerAppearance {
    /// Render a single contextual 16×16 drawing in row-major RGBA8.
    /// Feet stay on the standing baseline throughout the action.
    pub fn gesture_sprite(&self, facing: Direction, gesture: FieldGesture) -> [u8; 1024] {
        use FieldGesture::*;

        let (mut art, pose) = self.dressed(facing, false, Travel::Walk, false);
        let profile = pose == Pose::Profile;
        let crouch = match gesture {
            CollectReach | SmashDrop => 2,
            CollectLift | CutSweep | CutFollow | SmashBrace => 1,
            _ => 0,
        };
        if profile {
            let back = matches!(gesture, CutWindup | SmashLift);
            let edge = if back { 15 } else { 0 };
            let chest = &mut art.0[..12];
            if chest.iter().all(|row| row[edge] == b'.') {
                for row in chest {
                    if back {
                        row.rotate_right(1);
                    } else {
                        row.rotate_left(1);
                    }
                }
            }
        }
        if crouch != 0 {
            // Shorten the knees, keeping headwear and glasses together.
            art.0.copy_within(..13 - crouch, crouch);
            art.0[..crouch].fill([b'.'; 16]);
        }
        if !matches!(gesture, CollectReach | CollectLift | CollectStow) {
            if profile {
                art.layer(2, 13, &[".#ud####dD#", "#orR#..#Rr#", ".###....##"]);
            } else {
                art.layer(3, 13, &[".#ud##dD#", "#orR##Rro#", ".##....##"]);
            }
        }
        match pose {
            Pose::Profile => art.side_action(gesture),
            Pose::Front => art.front_action(gesture),
            Pose::Back => art.back_action(gesture),
        }
        art.rgba(self, facing == Direction::Right)
    }
}

impl Canvas<16, 16> {
    fn side_action(&mut self, gesture: FieldGesture) {
        use FieldGesture::*;

        match gesture {
            CutWindup => self.layer(6, 8, &["...#ls#", "..#asS#", ".#vcC#", "#CcC#"]),
            CutSweep => self.layer(0, 10, &[".##", "#ls#avvc#", "#SSaacCC#", ".#######"]),
            CutFollow => self.layer(1, 11, &["...#vcC#", "#ls#avc#", "#sSaCC#", ".####"]),
            SmashLift => self.layer(0, 6, &[".##", "#ll#", "#ss#", "#ta#", ".#vc#", "..#ccC#", "...###"]),
            SmashDrop => self.layer(0, 11, &["...#vcC#", ".#aaCc#", "#lsSa#", "#sS##", ".##"]),
            SmashBrace => self.layer(1, 10, &["..##", ".#vcC#", "#lsaaC#", "#Ss###"]),
            CollectReach => self.layer(0, 12, &["...#vcC#", ".#saCc#", "#lsS##", ".##"]),
            CollectLift => self.layer(0, 9, &[".###", "#wff#", "#nwn#", "#wqq#", ".#lsaC#"]),
            CollectStow => self.layer(6, 10, &[".#fp#", "#vcals#", ".#cCS#"]),
        }
    }

    fn front_action(&mut self, gesture: FieldGesture) {
        use FieldGesture::*;

        match gesture {
            CutWindup => self.layer(10, 7, &["..###", ".#lls#", ".#ssa#", "#vca#", "#cC#", ".##"]),
            CutSweep => self.layer(4, 10, &[".####", "#ls#aavcc#", "#SSaaccCC#", ".########"]),
            CutFollow => self.layer(0, 11, &[".....#vcC#", ".#ls#avc#", "#SsaaCC#", ".######"]),
            SmashLift => self.layer(0, 6, &[".##..........##", "#ll#........#ll#", "#ss#........#ss#",
                "#ta#........#ta#", ".#vc#......#cC#", "..#cC#....#CC#"]),
            SmashDrop => self.layer(2, 11, &["#vc......cC#", "#cva....acC#", ".#CalslsAC#", "...#SSSS#", "....####"]),
            SmashBrace => self.layer(2, 11, &["#vc......cC#", ".#ac#..#ca#", "..#ls##ls#", "...##..##"]),
            CollectReach => self.layer(2, 11, &["#vc#", "#vcC#", ".#as#", "..#ls#", "...##"]),
            CollectLift => self.layer(5, 9, &[".###", "#wff#", "#nwn#", "#wqq#", "ls##sS"]),
            CollectStow => self.layer(8, 10, &[".#pf#", "#aslc#", "#cCC#"]),
        }
    }

    fn back_action(&mut self, gesture: FieldGesture) {
        use FieldGesture::*;

        match gesture {
            CutWindup => self.layer(0, 7, &[".##", "#ll#", "#ssa#", ".#ac#", "..#C#"]),
            CutSweep => self.layer(1, 8, &[".#ls", "#cC#", "#vcc#", ".#CC#"]),
            CutFollow => self.layer(11, 9, &["..##", ".#sl#", "#vaS#", "#cC#"]),
            SmashLift => self.layer(0, 6, &[".##..........##", "#ls#........#ls#", "#sS#........#sS#",
                ".#a#........#a#", ".#vc#......#cC#", "..#C#......#C#"]),
            SmashDrop => self.layer(1, 10, &[".#vc......cC#", "#vcc......ccC#", "#ca#......#aC#", ".##........##"]),
            SmashBrace => self.layer(1, 10, &[".#ta......at#", ".#vc......cC#", "..#C......C#"]),
            CollectReach => self.layer(11, 11, &["#vc#", ".#ca#", "..#s#", "..##"]),
            CollectLift => self.layer(11, 8, &[".###", "#wff#", "#nwn#", "#wqq#", "#als#"]),
            CollectStow => self.layer(8, 9, &[".###", "#pf#", "#lsaC#", ".#cC#"]),
        }
    }
}
