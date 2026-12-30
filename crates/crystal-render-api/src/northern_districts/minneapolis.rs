//! Downtown Minneapolis lots. Several addresses share a brick pattern, with
//! only the sign or door panel distinguishing them in the source artwork.

use super::{Kind, Lot, Panel};

/// Public doors with their own source plans in Minneapolis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Building {
    /// River Inn on the south riverwalk.
    RiverInn,
    /// Music Room.
    Music,
    /// Community Kitchen.
    Kitchen,
    /// Community Library.
    Library,
    /// Battle Club.
    Club,
    /// Garden Flat.
    Garden,
    /// Bookbinder.
    Bindery,
    /// Pattern Studio.
    Pattern,
    /// River Naturalist.
    Naturalist,
}

impl Building {
    pub(super) const fn lot(self) -> Lot {
        let address = match self {
            Self::RiverInn => [53, 59],
            Self::Music => [57, 9],
            Self::Kitchen => [73, 53],
            Self::Library => [66, 9],
            Self::Club => [70, 45],
            Self::Garden => [60, 17],
            Self::Bindery => [74, 17],
            Self::Pattern => [65, 17],
            Self::Naturalist => [53, 17],
        };
        let (width, depth, offset) = match self {
            Self::Library | Self::Club => (10, 8, 4),
            Self::RiverInn | Self::Music | Self::Kitchen => (8, 6, 5),
            Self::Garden | Self::Bindery => (4, 4, 2),
            Self::Naturalist | Self::Pattern => (4, 4, 1),
        };
        Lot {
            owner: "MnMinneapolis",
            bank: "mn_minneapolis_city",
            address,
            width,
            depth,
            offset,
            kind: Kind::Minneapolis(self),
        }
    }

    pub(super) fn panel(self, index: usize) -> Option<Panel> {
        match self {
            Self::Library | Self::Club => {
                let entry = if self == Self::Library {
                    Panel(0xd4, 0x7c7d6e6e_7e7f6f6f_6a6b6464_6c6d6565)
                } else {
                    Panel(0xe5, 0x74756e6e_76776f6f_6a6b6464_6c6d6565)
                };
                [
                    Panel(0xba, 0x60606060_60616161_61616161_61616161),
                    Panel(0xbb, 0x61616161_61616161_61616161_61616161),
                    Panel(0xbb, 0x61616161_61616161_61616161_61616161),
                    Panel(0xbb, 0x61616161_61616161_61616161_61616161),
                    Panel(0xbc, 0x60606060_61616160_61616161_61616161),
                    Panel(0xbd, 0x62626464_63636565_63636464_63636565),
                    Panel(0xbe, 0x63636464_63636565_63636464_63636565),
                    Panel(0xbe, 0x63636464_63636565_63636464_63636565),
                    Panel(0xbe, 0x63636464_63636565_63636464_63636565),
                    Panel(0xbf, 0x64646262_65656363_64646363_65656363),
                    Panel(0xbd, 0x62626464_63636565_63636464_63636565),
                    Panel(0xbe, 0x63636464_63636565_63636464_63636565),
                    Panel(0xbe, 0x63636464_63636565_63636464_63636565),
                    Panel(0xbe, 0x63636464_63636565_63636464_63636565),
                    Panel(0xbf, 0x64646262_65656363_64646363_65656363),
                    Panel(0xca, 0x6e6e6e6e_6f6f6f6f_63636464_63636565),
                    Panel(0xcb, 0x6e6e6e6e_6f6f6f6f_63636464_63636565),
                    entry,
                    Panel(0xcd, 0x6e6e6e6e_6f6f6f6f_64646363_65656363),
                    Panel(0xce, 0x6e6e6e6e_6f6f6f6f_64646363_65656363),
                ]
                .get(index)
                .copied()
            }
            Self::RiverInn | Self::Music | Self::Kitchen => {
                let entry = if self == Self::RiverInn {
                    Panel(0xf8, 0x63637475_63637677_63636a6b_63636c6d)
                } else {
                    Panel(0xd3, 0x63636464_63636565_63636a6b_63636c6d)
                };
                [
                    Panel(0xc0, 0x60606060_60616161_61616161_61616161),
                    Panel(0xc1, 0x61616161_61616161_61616161_61616161),
                    Panel(0xc1, 0x61616161_61616161_61616161_61616161),
                    Panel(0xc2, 0x60606060_61616160_61616161_61616161),
                    Panel(0xc3, 0x62626464_63636565_63636464_63636565),
                    Panel(0xc4, 0x63636464_63636565_63636464_63636565),
                    Panel(0xc4, 0x63636464_63636565_63636464_63636565),
                    Panel(0xc5, 0x64646262_65656363_64646363_65656363),
                    Panel(0xcf, 0x63636464_63636565_63636464_63636565),
                    Panel(0xd2, 0x63636464_63636565_63636464_63636565),
                    entry,
                    Panel(0xd1, 0x64646363_65656363_64646363_65656363),
                ]
                .get(index)
                .copied()
            }
            Self::Garden | Self::Bindery => [
                Panel(0xc6, 0x60606161_60616161_61616161_61616161),
                Panel(0xc7, 0x61616060_61616160_61616161_61616161),
                Panel(0xd5, 0x63636464_63636565_63636464_63636565),
                if self == Self::Garden {
                    Panel(0xe3, 0x66676363_68696363_6a6b6363_6c6d6363)
                } else {
                    Panel(0xe4, 0x7c7d6363_7e7f6363_6a6b6363_6c6d6363)
                },
            ]
            .get(index)
            .copied(),
            Self::Naturalist | Self::Pattern => [
                Panel(0xc8, 0x60606161_60616161_61616161_61616161),
                Panel(0xc9, 0x61616060_61616160_61616161_61616161),
                if self == Self::Naturalist {
                    Panel(0xe2, 0x63636667_63636869_63636a6b_63636c6d)
                } else {
                    Panel(0xda, 0x63636464_63636565_63636a6b_63636c6d)
                },
                Panel(0xdb, 0x64646363_65656363_64646363_65656363),
            ]
            .get(index)
            .copied(),
        }
    }
}
