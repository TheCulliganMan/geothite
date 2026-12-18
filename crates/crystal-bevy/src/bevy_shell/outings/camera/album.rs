//! Reprint negatives at their recorded moment. Thumbnails sample that same
//! image so a pose, a passing storm or the edge of a crop stays intact.
use crystal_core::northstar::Photo;
use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE};
use super::super::{Visit, scenery};
use super::CAPACITY;
use super::club::Award;

pub(super) fn print(c: &mut Canvas, p: &Photo, v: &Visit) {
    if c.0.pixels.is_empty() {
        return;
    }
    let sky = scenery::from_photo(p);
    let t = i32::from(p.moment);
    scenery::shore(c, sky, t);
    let scale = i32::from(p.scale);
    let x = i32::from(p.left) + 8 * scale;
    let y = i32::from(p.top) + 16 * scale;
    c.oval(x, y - 1, scale * 6, scale, NIGHT);
    if p.pose % 4 == 0
        && scale >= 3
        && let Some(frame) = v.art.portrait(&p.species, p.shiny, i32::from(p.step))
    {
        c.portrait(frame, x, y, scale * 16);
    } else {
        c.walker(
            v.art.get(&p.species, p.shiny),
            x,
            y,
            scale,
            p.pose % 4,
            i32::from(p.step),
        );
    }
    if p.pose >= 4 {
        c.star(x - 6 * scale, y - 13 * scale, 4, GOLD);
        c.star(x + 7 * scale, y - 6 * scale, 2, WHITE);
        c.star(x - 5 * scale, y - 14 * scale, 1, WHITE);
    }
    scenery::air(c, sky, t);
}

fn thumbnail(c: &mut Canvas, p: &Photo, v: &Visit, x: i32, y: i32, width: i32) {
    if c.0.pixels.is_empty() {
        return;
    }
    let mut image = Canvas::new(true);
    print(&mut image, p, v);
    let height = width * 144 / 160;
    for row in 0..height {
        let sy = (2 * row + 1) * 144 / (2 * height);
        for col in 0..width {
            let sx = (2 * col + 1) * 160 / (2 * width);
            let start = 4 * (sy * 160 + sx) as usize;
            let rgb = &image.0.pixels[start..start + 3];
            c.dot(x + col, y + row, [rgb[0], rgb[1], rgb[2]]);
        }
    }
}

pub(super) fn rating(p: &Photo) -> String {
    if p.stars == 1 {
        "1 STAR".to_owned()
    } else {
        format!("{} STARS", p.stars)
    }
}

fn details(c: &mut Canvas, p: &Photo, y: i32) {
    let name = p.name.chars().take(12).collect::<String>();
    let subject = if p.visitor {
        "GUEST"
    } else if p.shiny {
        "SHINY"
    } else {
        "TEAM"
    };
    c.center(y, &format!("{name}  {subject}  {:02}H", p.hour), PAPER);
    let sky = scenery::from_photo(p);
    c.center(
        y + 10,
        &format!("{}  {}", sky.region.name(), sky.weather.name()),
        MINT,
    );
}

pub(super) fn contact(c: &mut Canvas, p: &Photo, v: &Visit, state: &GameState) {
    print(c, p, v);
    c.header("CONTACT PRINT", &rating(p));
    if c.0.pixels.is_empty() {
        details(c, p, 25);
    }
    c.rect(0, 116, 160, 14, NAVY);
    let book = &state.northstar;
    if book.photos.len() >= CAPACITY {
        c.center(119, "ALBUM FULL  PICK A SWAP", GOLD);
        c.footer("A COMPARE     B RESHOOT");
    } else {
        let award = Award::preview(book, state.money, p, None);
        if award.jobs != 0 {
            c.center(119, &format!("{}  +¥{}", award.title(), award.paid), GOLD);
        } else {
            c.center(
                119,
                &format!("{} OF {CAPACITY} PRINTS", book.photos.len()),
                MINT,
            );
        }
        c.footer("A KEEP    B RESHOOT");
    }
}

pub(super) fn browse(c: &mut Canvas, v: &Visit, photos: &[Photo], index: usize, delete: bool) {
    let n = photos.len();
    let Some(p) = photos.get(index) else {
        c.header("ALBUM", &format!("0/{CAPACITY}"));
        c.frame(45, 25, 70, 61, PAPER, NAVY);
        c.oval(64, 41, 7, 7, GOLD);
        for i in 0..25 {
            c.rect(89 - i, 49 + i, 2 * i + 1, 1, SEA);
        }
        for i in 0..16 {
            c.rect(63 - i, 58 + i, 2 * i + 1, 1, MINT);
        }
        c.star(102, 37, 3, WHITE);
        c.center(95, "A FRESH ROLL OF FILM", PAPER);
        c.center(110, "SNAP WITH A  THEN A KEEP", MINT);
        c.footer("B CAMERA     START JOBS");
        return;
    };
    c.header(&format!("ALBUM {}/{n}", index + 1), &rating(p));
    c.gradient(14, 88, NAVY, SEA);
    c.rect(0, 34, 160, 48, NIGHT);
    for x in (3..160).step_by(8) {
        c.rect(x, 37, 4, 4, SKY);
        c.rect(x, 75, 4, 4, SKY);
    }
    if n > 1 {
        thumbnail(c, &photos[(index + n - 1) % n], v, 1, 44, 30);
        thumbnail(c, &photos[(index + 1) % n], v, 129, 44, 30);
        c.text(13, 87, "<", PAPER);
        c.text(142, 87, ">", PAPER);
    }
    c.frame(32, 15, 96, 86, WHITE, PAPER);
    thumbnail(c, p, v, 35, 17, 90);
    details(c, p, 103);
    if delete {
        c.center(123, "DELETE THIS PHOTO?", RED);
        c.footer("A DELETE   B CANCEL");
    } else {
        c.center(123, "L/R MOVE  U/D 6  B BACK", SKY);
        c.footer("A FULL SEL DEL START JOBS");
    }
}

pub(super) fn full(c: &mut Canvas, v: &Visit, photos: &[Photo], index: usize) {
    let p = &photos[index];
    print(c, p, v);
    if c.0.pixels.is_empty() {
        c.header(
            &format!("FULL PRINT {}/{}", index + 1, photos.len()),
            &rating(p),
        );
        details(c, p, 25);
        c.footer("L/R BROWSE   B BACK");
    }
}

pub(super) fn compare(
    c: &mut Canvas,
    v: &Visit,
    state: &GameState,
    index: usize,
    shot: &Photo,
    confirm: bool,
) {
    let old = &state.northstar.photos[index];
    c.header("ALBUM FULL", &format!("SWAP {}/{CAPACITY}", index + 1));
    for (x, photo, title, ink) in [(5, old, "< OLD >", RED), (85, shot, "NEW", MINT)] {
        c.middle(x + 35, 16, title, ink);
        c.frame(x - 2, 25, 74, 67, ink, PAPER);
        thumbnail(c, photo, v, x, 27, 70);
        let name = photo.name.chars().take(11).collect::<String>();
        c.middle(x + 35, 94, &name, PAPER);
        c.middle(x + 35, 103, &rating(photo), GOLD);
    }
    let award = Award::preview(&state.northstar, state.money, shot, Some(index));
    if confirm {
        c.center(117, "REPLACE THE OLD PRINT?", RED);
        c.footer("A REPLACE   B CANCEL");
    } else {
        if award.jobs == 0 {
            c.center(117, "L/R PICK OLD   U/D JUMP 6", SKY);
        } else {
            c.center(117, &format!("{}  +¥{}", award.title(), award.paid), GOLD);
        }
        c.footer("L/R PICK   A SWAP  B BACK");
    }
}
