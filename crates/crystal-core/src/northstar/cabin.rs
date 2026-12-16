//! Player homes. Inventory includes placed furniture. Picking an item up
//! never transfers it to another inventory, including on a guest visit.
use serde::{Deserialize, Serialize};

/// A single placed piece, in room-local tile coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Furniture {
    pub kind: u8,
    pub room: u8,
    pub x: u8,
    pub y: u8,
    pub rotation: u8,
}

/// One deed covers a great room and up to two additional wings. All
/// visitors see the finishes and placed pieces, never the inventory.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cabin {
    pub owned: bool,
    pub plot: u8,
    pub rooms: u8,
    pub walls: [u8; 3],
    pub boards: [u8; 3],
    pub goods: [u8; 24],
    pub floor: Vec<Furniture>,
    pub last_nap: u32,
    pub guestbook: Vec<String>,
    pub bookmarks: Vec<String>,
}

impl Cabin {
    /// Locations reserved for the landing and the two connecting doors.
    pub fn doorway(x: u8, y: u8) -> bool {
        matches!((x, y), (4, 4) | (0, 3) | (8, 3))
    }

    /// Returns the piece on this tile, if any.
    pub fn at(&self, room: u8, x: u8, y: u8) -> Option<usize> {
        self.floor
            .iter()
            .position(|p| (p.room, p.x, p.y) == (room, x, y))
    }

    /// Number of additional copies available to place.
    pub fn available(&self, kind: u8) -> u8 {
        let owned = self.goods.get(usize::from(kind)).copied().unwrap_or(0);
        owned.saturating_sub(self.floor.iter().filter(|p| p.kind == kind).count() as u8)
    }

    /// Checks guestbook limits, duplicate or missing pieces and room access.
    /// Returns the violated constraint on invalid saves or imported visits.
    pub fn validate(&self) -> Result<(), String> {
        if self.owned != (self.rooms > 0)
            || self.rooms > 3
            || self.plot >= 3
            || self.walls.iter().chain(&self.boards).any(|&i| i >= 6)
            || self.guestbook.len() > 12
            || self
                .guestbook
                .iter()
                .any(|s| s.len() > 40 || s.chars().any(char::is_control))
            || self.bookmarks.len() > 6
            || self
                .bookmarks
                .iter()
                .any(|s| s.len() > 200 || !s.bytes().all(|b| b.is_ascii_alphanumeric()))
            || self.floor.len() > 45
            || self
                .goods
                .iter()
                .enumerate()
                .any(|(i, &n)| n > 45 || i >= 16 && n > 1)
        {
            return Err("Invalid cabin records".into());
        }
        let mut left = self.goods;
        let mut rooms = [[false; 45]; 3];
        for item in &self.floor {
            let Some(count) = left.get_mut(item.kind as usize) else {
                return Err("Unknown furnishing".into());
            };
            if *count == 0
                || item.room >= self.rooms
                || item.x >= 9
                || item.y >= 5
                || item.rotation > 3
                || Self::doorway(item.x, item.y)
            {
                return Err("Keep doors and stairs open".into());
            }
            let cell = &mut rooms[item.room as usize][usize::from(item.y * 9 + item.x)];
            if *cell {
                return Err("That tile is occupied".into());
            }
            *cell = true;
            *count -= 1;
        }
        for occupied in rooms.iter().take(self.rooms as usize) {
            if occupied.iter().filter(|&&v| v).count() > 15 {
                return Err("15 pieces per room".into());
            }
            let mut seen = [false; 45];
            let mut pending = vec![40usize];
            seen[40] = true;
            while let Some(i) = pending.pop() {
                for j in [i.wrapping_sub(9), i.wrapping_sub(1), i + 1, i + 9] {
                    if j >= 45 || (i % 9).abs_diff(j % 9) > 1 || seen[j] {
                        continue;
                    }
                    seen[j] = true;
                    if !occupied[j] {
                        pending.push(j);
                    }
                }
            }
            if seen.contains(&false) {
                return Err("Keep a clear path".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Cabin, Furniture};

    #[test]
    fn doorways_overlap_and_unreachable_furniture_are_refused() {
        let mut home = Cabin {
            owned: true,
            rooms: 1,
            ..Default::default()
        };
        home.goods[0] = 4;
        let piece = Furniture {
            room: 0,
            x: 4,
            y: 4,
            kind: 0,
            rotation: 0,
        };
        home.floor.push(piece);
        assert!(home.validate().is_err());
        home.floor[0].y = 0;
        assert_eq!(home.validate(), Ok(()));
        home.floor.push(home.floor[0]);
        assert!(home.validate().is_err());
        home.floor.clear();
        for (x, y) in [(0, 1), (1, 0)] {
            home.floor.push(Furniture { x, y, ..piece });
        }
        assert!(home.validate().is_err());
        home.floor.pop();
        assert_eq!(home.validate(), Ok(()));
        assert_eq!(home.available(0), 3);
    }
}
