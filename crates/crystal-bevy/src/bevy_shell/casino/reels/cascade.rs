//! Evaluate all three rows before collapsing a column. Keep each board so the
//! screen can show the exact order of hits without consuming another draw.

use super::super::portraits::CAST;
use super::{Cue, GLOW, Wallet, stop};

pub(super) type Grid = [[u8; 5]; 3];
pub(super) const FLASH: usize = 26;
pub(super) const DROP: usize = 18;
pub(super) const PAY: [u16; 3] = [3, 6, 20];
const WAVE: usize = FLASH + DROP;
const LIMIT: usize = 4;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Wave {
    pub(super) grid: Grid,
    cleared: [u8; 3],
    pub(super) prize: u16,
}

impl Wave {
    pub(super) fn new(grid: Grid, bonus: bool) -> Self {
        let mut prize = 0;
        let mut cleared = [0; 3];
        for (y, row) in grid.iter().enumerate() {
            let mut x = 0;
            while x < row.len() {
                let start = x;
                x += 1;
                while x < row.len() && row[x] == row[start] {
                    x += 1;
                }
                let length = x - start;
                if length >= 3 {
                    cleared[y] = ((1 << length) - 1) << start;
                    prize += PAY[length - 3];
                }
            }
        }
        if bonus {
            prize *= 2;
        }
        Self {
            grid,
            cleared,
            prize,
        }
    }

    pub(super) fn hit(&self, x: usize, y: usize) -> bool {
        self.cleared[y] & (1 << x) != 0
    }

    pub(super) fn refill(&self, wallet: &mut Wallet<'_>) -> Grid {
        let mut grid = [[0; 5]; 3];
        for x in 0..5 {
            let mut free = 3;
            for y in (0..3).rev() {
                if !self.hit(x, y) {
                    free -= 1;
                    grid[free][x] = self.grid[y][x];
                }
            }
            for row in &mut grid[..free] {
                row[x] = wallet.draw(CAST.len()) as u8;
            }
        }
        grid
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Cascade {
    pub(super) before: Grid,
    pub(super) waves: Vec<Wave>,
}

impl Cascade {
    pub(super) fn new() -> Self {
        Self {
            before: [[0, 4, 2, 1, 3], [1, 5, 3, 0, 4], [3, 2, 1, 5, 2]],
            waves: Vec::new(),
        }
    }

    pub(super) fn spin(&mut self, wallet: &mut Wallet<'_>) {
        if let Some(previous) = self.waves.last() {
            self.before = previous.grid;
        }
        self.waves.clear();
        let grid = std::array::from_fn(|_| std::array::from_fn(|_| wallet.draw(CAST.len()) as u8));
        self.waves.push(Wave::new(grid, false));
        while self.waves.len() < LIMIT {
            let wave = self.waves.last().expect("initial spin");
            if wave.prize == 0 {
                break;
            }
            let grid = wave.refill(wallet);
            self.waves.push(Wave::new(grid, true));
        }
    }

    pub(super) fn duration(&self) -> usize {
        stop(4) + (self.waves.len() - 1) * WAVE + GLOW
    }

    pub(super) fn multiplier(&self) -> u16 {
        self.waves.iter().map(|wave| wave.prize).sum()
    }

    pub(super) fn cue(&self, crossed: impl Fn(usize) -> bool) -> Option<Cue> {
        for i in (1..self.waves.len()).rev() {
            let landed = stop(4) + i * WAVE;
            if crossed(landed) {
                return Some(Cue::Stop);
            }
            if crossed(landed - DROP) {
                return Some(Cue::Bonus);
            }
        }
        (0..5).any(|x| crossed(stop(x))).then_some(Cue::Stop)
    }

    pub(super) fn current(&self, frame: usize) -> (usize, usize) {
        let elapsed = frame.saturating_sub(stop(4));
        (elapsed / WAVE, elapsed % WAVE)
    }

    pub(super) fn status(&self, frame: usize) -> String {
        if frame < stop(4) {
            return "MATCH ACROSS ANY ROW".into();
        }
        let (index, age) = self.current(frame);
        let prize = self.waves[index].prize;
        if age >= FLASH {
            "NEXT DROP   DOUBLE PAY".into()
        } else if prize == 0 {
            "REELS STOPPED".into()
        } else {
            format!("WAVE {}/4    WON {prize}×", index + 1)
        }
    }

    pub(super) fn summary(&self) -> String {
        let count = self.waves.iter().filter(|w| w.prize > 0).count();
        if count != 1 {
            return format!("{count} WAVES");
        }
        let wave = &self.waves[0];
        let mut runs = wave.cleared.iter().enumerate().filter(|(_, mask)| **mask != 0);
        let (y, &mask) = runs.next().expect("a paid wave has a run");
        if runs.next().is_some() {
            return "MULTI ROW".into();
        }
        let symbol = wave.grid[y][mask.trailing_zeros() as usize];
        let name = CAST[symbol as usize].name;
        format!("{} {name}", mask.count_ones())
    }

    pub(super) fn matched(&self, length: usize) -> bool {
        self.waves.iter().any(|wave| {
            wave.cleared.iter().any(|row| row.count_ones() as usize == length)
        })
    }

    pub(super) fn lines(&self) -> String {
        let mut results = String::new();
        for (index, wave) in self.waves.iter().enumerate() {
            if wave.prize == 0 {
                break;
            }
            results.push_str(&format!("WAVE {} WON {}×\n", index + 1, wave.prize));
            for (y, &mask) in wave.cleared.iter().enumerate() {
                if mask != 0 {
                    let row = y + 1;
                    let symbol = wave.grid[y][mask.trailing_zeros() as usize];
                    let name = CAST[symbol as usize].name;
                    results.push_str(&format!("ROW {row}  {} {name}\n", mask.count_ones()));
                }
            }
        }
        if let Some(last) = self.waves.last() {
            for row in last.grid {
                let names = row.map(|symbol| CAST[symbol as usize].name);
                results.push_str(&names.join(" "));
                results.push('\n');
            }
        }
        results
    }
}
