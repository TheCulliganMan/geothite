use super::{Color, mix};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::bevy_shell) enum Motif {
    Calcite,
    Mushrooms,
    Lamps,
    Ore,
    Agate,
    Basin,
    Frost,
}

#[derive(Clone, Copy)]
pub(in crate::bevy_shell) struct Style {
    pub(in crate::bevy_shell) map: &'static str,
    pub(in crate::bevy_shell) shadow: Color,
    pub(in crate::bevy_shell) rock: Color,
    pub(in crate::bevy_shell) ground: Color,
    pub(in crate::bevy_shell) sun: Color,
    pub(in crate::bevy_shell) glow: Color,
    pub(in crate::bevy_shell) water: Color,
    pub(in crate::bevy_shell) motif: Motif,
}

impl Style {
    pub(in crate::bevy_shell) fn room(map: &str, sheet: &str) -> Option<Self> {
        use Motif::{Agate, Basin, Calcite, Frost, Lamps, Mushrooms, Ore};
        // Night rock, broken face, path, lit rim, local light, pool.
        let (name, motif, colors): (_, _, [u32; 6]) = match map {
            "MnR01Cave1F" => (
                "MnR01Cave1F",
                Calcite,
                [0x211e38, 0x674d6c, 0xc99478, 0xffdda5, 0xffb94e, 0x394783],
            ),
            "MnDriftlessLampGallery" => (
                "MnDriftlessLampGallery",
                Lamps,
                [0x221a32, 0x5d405b, 0xbb897b, 0xffca8a, 0xffa14d, 0x384573],
            ),
            "MnR03Cave1F" => (
                "MnR03Cave1F",
                Mushrooms,
                [0x101e34, 0x364362, 0x779598, 0xc4d5bc, 0x48ffcb, 0x19527c],
            ),
            "MnR05RockCut" => (
                "MnR05RockCut",
                Agate,
                [0x291932, 0x71394a, 0xc07a59, 0xffcc86, 0xff743e, 0x31517e],
            ),
            "MnR09Cave1F" => (
                "MnR09Cave1F",
                Lamps,
                [0x22182c, 0x614053, 0xad796a, 0xffca8a, 0xffb442, 0x354267],
            ),
            "MnIronDrillApproach" => (
                "MnIronDrillApproach",
                Lamps,
                [0x20162c, 0x663446, 0xa86553, 0xf6a569, 0xff763a, 0x304373],
            ),
            "MnIronHaulage" => (
                "MnIronHaulage",
                Lamps,
                [0x201c30, 0x544050, 0xa57b68, 0xf6bc76, 0xffb331, 0x2f446a],
            ),
            "MnIronVentilation" => (
                "MnIronVentilation",
                Lamps,
                [0x12192c, 0x34445b, 0x8193a0, 0xc5d3d0, 0x73ddff, 0x2e4d7d],
            ),
            "MnIronSump" => (
                "MnIronSump",
                Lamps,
                [0x101929, 0x304654, 0x6e8982, 0xbdd2a7, 0x59f6bb, 0x124e69],
            ),
            "MnIronPumpGallery" => (
                "MnIronPumpGallery",
                Lamps,
                [0x1a1a30, 0x40425c, 0x8f8795, 0xe4c893, 0xffdb74, 0x315384],
            ),
            "MnIronDrillCore" => (
                "MnIronDrillCore",
                Lamps,
                [0x201526, 0x602f3d, 0x996058, 0xffb16c, 0xff5526, 0x33496d],
            ),
            "MnR10Cave1F" => (
                "MnR10Cave1F",
                Ore,
                [0x251625, 0x703446, 0xb36757, 0xfac688, 0x60edc1, 0x263f72],
            ),
            "MnR12Cave1F" => (
                "MnR12Cave1F",
                Calcite,
                [0x111b35, 0x344875, 0x8198ba, 0xc3e6e0, 0x4ceeff, 0x204d89],
            ),
            "MnR13Cave1F" => (
                "MnR13Cave1F",
                Mushrooms,
                [0x102330, 0x345657, 0x8b9c77, 0xe2d597, 0xbcff6a, 0x116074],
            ),
            "MnR17Cave1F" => (
                "MnR17Cave1F",
                Mushrooms,
                [0x231637, 0x58406b, 0xa0809e, 0xffcbcb, 0xf485f5, 0x45417c],
            ),
            "MnR20Cave1F" => (
                "MnR20Cave1F",
                Agate,
                [0x181435, 0x434071, 0x9084b2, 0xe3cffb, 0xaf95ff, 0x2e427d],
            ),
            "MnR13CaveB1F" => (
                "MnR13CaveB1F",
                Basin,
                [0x102936, 0x345e59, 0x70917f, 0xd3e6ad, 0x5ce2ba, 0x145d75],
            ),
            "MnR10CaveB1F" => (
                "MnR10CaveB1F",
                Ore,
                [0x211927, 0x704448, 0xb47d5b, 0xfed18e, 0xffb247, 0x354475],
            ),
            "MnR17CaveB1F" => (
                "MnR17CaveB1F",
                Calcite,
                [0x231a35, 0x65517b, 0x9686aa, 0xe8cafa, 0xcc9cfe, 0x45417c],
            ),
            "MnR17CaveB2F" => (
                "MnR17CaveB2F",
                Frost,
                [0x14243e, 0x42658d, 0x9fbfdf, 0xe4f6fb, 0x75e9e2, 0x2765ab],
            ),
            "MnR20CaveB1F" => (
                "MnR20CaveB1F",
                Frost,
                [0x202042, 0x585f98, 0xa2a8e3, 0xe4ecff, 0xb1a6ff, 0x31558d],
            ),
            "MnInnerBasin" => (
                "MnInnerBasin",
                Basin,
                [0x101b33, 0x31506a, 0x799eaa, 0xf7d988, 0x57ffd7, 0x15477b],
            ),
            "MnSuperiorIceCave1F" => (
                "MnSuperiorIceCave1F",
                Frost,
                [0x152d40, 0x467582, 0x9cc2d0, 0xe4faff, 0x81eff2, 0x297eab],
            ),
            "MnSuperiorIceCaveB1F" => (
                "MnSuperiorIceCaveB1F",
                Frost,
                [0x111f3b, 0x295b79, 0x75a9ca, 0xd1f4ff, 0x81e6ff, 0x215b8c],
            ),
            "MnVoyageursIce1F" => (
                "MnVoyageursIce1F",
                Frost,
                [0x14204a, 0x444e93, 0x9ba9ef, 0xddf6ff, 0x57edff, 0x2765ab],
            ),
            "MnVoyageursIceB1F" => (
                "MnVoyageursIceB1F",
                Frost,
                [0x101c3a, 0x234974, 0x6485bd, 0xceeeff, 0x61ffd3, 0x215792],
            ),
            _ => return None,
        };
        let valid = match sheet {
            "ice_path" => motif == Frost,
            "cave" | "dark_cave" => motif != Frost,
            "mn_iron_haulage_rock" => matches!(map, "MnIronHaulage" | "MnIronPumpGallery"),
            "mn_iron_sump_rock" => map == "MnIronSump",
            "mn_iron_vent_rock" => map == "MnIronVentilation",
            "mn_iron_core_rock" => map == "MnIronDrillCore",
            "mn_r05_rock_cut" => map == "MnR05RockCut",
            _ => false,
        };
        let [shadow, rock, ground, sun, glow, water] = colors.map(|rgb| {
            let [_, r, g, b] = rgb.to_be_bytes();
            [r, g, b]
        });
        valid.then_some(Self {
            map: name,
            shadow,
            rock,
            ground,
            sun,
            glow,
            water,
            motif,
        })
    }

    /// Cave stone is already lit. A second night tint makes floor markings
    /// read as holes. Keep them in the local dust and mineral colors.
    pub(in crate::bevy_shell) fn floor_inks(self) -> [Color; 4] {
        [
            mix(self.ground, self.sun, 20),
            mix(self.ground, self.sun, 9),
            mix(self.ground, self.rock, 8),
            mix(self.ground, self.rock, 16),
        ]
    }

    pub(super) fn industrial_sheet(self, block: u16) -> bool {
        block >= 0x40
            && matches!(
                self.map,
                "MnIronHaulage"
                    | "MnIronPumpGallery"
                    | "MnIronDrillCore"
                    | "MnIronVentilation"
                    | "MnIronSump"
            )
    }

    pub(super) fn rock(self, id: u16) -> bool {
        match self.map {
            "MnSuperiorIceCave1F" | "MnSuperiorIceCaveB1F" | "MnVoyageursIce1F" | "MnVoyageursIceB1F" | "MnR17CaveB2F" | "MnR20CaveB1F" => {
                matches!(id, 0x47..=0x49)
            }
            "MnR10CaveB1F" | "MnR13CaveB1F" | "MnR17CaveB1F" => {
                matches!(id, 0x34 | 0x50 | 0x5e..=0x62)
            }
            "MnIronHaulage" | "MnIronPumpGallery" => matches!(id, 0x51 | 0x64 | 0x65),
            "MnIronSump" => matches!(id, 0x4c | 0x54 | 0x55),
            "MnIronVentilation" => matches!(id, 0x4c | 0x4e | 0x4f),
            "MnIronDrillCore" => matches!(id, 0x48 | 0x55 | 0x56),
            "MnR05RockCut" => matches!(id, 0x62 | 0x66 | 0x67),
            _ => matches!(id, 0x50 | 0x5e..=0x62),
        }
    }
}
