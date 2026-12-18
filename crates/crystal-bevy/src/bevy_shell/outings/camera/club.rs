//! Preview and award the very same jobs against the album that will remain.
use std::collections::BTreeSet;

use crystal_core::northstar::weather::Region;
use crystal_core::northstar::{Northstar, Photo};

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, SEA, SKY};
use super::super::scenery;

// Positions are permanent save bits.
pub(super) const JOBS: [(&str, &str); 8] = [
    ("FIRST PRINT", "KEEP A 3 STAR PRINT"),
    ("HOLD THAT POSE", "CATCH THE GOLD SPARK"),
    ("LOCAL VISITOR", "WILD GUEST AT 3 STARS"),
    ("HARBOR LIGHT", "SUPERIOR  20H TO 05H"),
    ("POSTCARD", "KEEP A 5 STAR PRINT"),
    ("STORM CHASER", "RAIN OR SNOW  4 STARS"),
    ("ROAD TRIP", "KEEP 4 DIFFERENT REGIONS"),
    ("FIELD GUIDE", "KEEP 8 DIFFERENT SPECIES"),
];

fn diversity<'a>(photos: impl Iterator<Item = &'a Photo>) -> (u32, usize) {
    let mut regions = 0u16;
    let mut species = BTreeSet::new();
    for photo in photos {
        regions |= 1 << photo.landscape;
        species.insert(photo.species.as_str());
    }
    (regions.count_ones(), species.len())
}

pub(super) struct Award {
    pub(super) jobs: u16,
    pub(super) paid: u32,
}

impl Award {
    pub(super) fn preview(
        book: &Northstar,
        money: u32,
        shot: &Photo,
        replace: Option<usize>,
    ) -> Self {
        let retained = book
            .photos
            .iter()
            .enumerate()
            .filter_map(|(i, photo)| (Some(i) != replace).then_some(photo));
        let (regions, species) = diversity(retained.chain([shot]));
        let sky = scenery::from_photo(shot);
        let earned = [
            shot.stars >= 3,
            shot.pose >= 4,
            shot.visitor && shot.stars >= 3,
            sky.region == Region::Superior && sky.night(),
            shot.stars == 5,
            (sky.weather.wet() || sky.weather.snowing()) && shot.stars >= 4,
            regions >= 4,
            species >= 8,
        ];
        let mut jobs = 0u16;
        for (i, done) in earned.into_iter().enumerate() {
            if done && book.challenges & (1 << i) == 0 {
                jobs |= 1 << i;
            }
        }
        let paid = (jobs.count_ones() * 500).min(999_999u32.saturating_sub(money));
        Self { jobs, paid }
    }

    pub(super) fn title(&self) -> String {
        if self.jobs.count_ones() == 1 {
            JOBS[self.jobs.trailing_zeros() as usize].0.to_owned()
        } else {
            format!("{} NEW PHOTO AWARDS", self.jobs.count_ones())
        }
    }
}

pub(super) fn first_job(book: &Northstar, fresh: u16) -> usize {
    let priority = if fresh != 0 { fresh } else { !book.challenges };
    (0..JOBS.len())
        .find(|i| priority & (1 << i) != 0)
        .unwrap_or(0)
}

pub(super) fn draw(c: &mut Canvas, book: &Northstar, fresh: u16, selected: usize) {
    let (regions, species) = diversity(book.photos.iter());
    let total = (book.challenges & 0xff).count_ones();
    c.header("PHOTO CLUB", &format!("{total}/8 AWARDS"));
    for (i, (name, _)) in JOBS.iter().enumerate() {
        let y = 15 + i as i32 * 11;
        let done = book.challenges & (1 << i) != 0;
        let status = if fresh & (1 << i) != 0 {
            "NEW".to_owned()
        } else if done {
            "DONE".to_owned()
        } else {
            match i {
                6 => format!("{regions}/4"),
                7 => format!("{species}/8"),
                _ => "OPEN".to_owned(),
            }
        };
        let active = i == selected;
        c.rect(3, y, 154, 10, if active { SEA } else { NAVY });
        if active {
            c.rect(3, y, 2, 10, GOLD);
            c.text(7, y + 1, ">", GOLD);
        }
        c.text(16, y + 1, name, if active { GOLD } else { PAPER });
        c.text(120, y + 1, &status, if done { MINT } else { SKY });
        if done {
            c.star(150, y + 4, 3, GOLD);
        }
    }
    c.frame(3, 104, 154, 25, SEA, NIGHT);
    c.center(108, JOBS[selected].1, MINT);
    c.center(118, "UP/DOWN   ¥500 EACH ONCE", SKY);
    c.footer("A CAMERA SEL ALBUM B BACK");
}
