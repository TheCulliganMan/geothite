//! The wall and readable sides of each archive cabinet are separate squares.
//! Check every glyph, including the original corner where two cases meet.
use super::{Model, Paint, Site};

const INK: Paint = [0.04, 0.024, 0.032];
const OAK: Paint = [0.43, 0.177, 0.076];
const DARK: Paint = [0.18, 0.068, 0.041];
const BRASS: Paint = [0.88, 0.47, 0.117];
const TEAL: Paint = [0.025, 0.218, 0.241];
const SLATE: Paint = [0.073, 0.098, 0.15];
const IVORY: Paint = [0.96, 0.805, 0.49];
const RED: Paint = [0.64, 0.091, 0.043];

pub(super) fn drawing(site: Site) -> Option<[u16; 4]> {
    let high = site.q < 2;
    Some(match (site.atlas, site.id) {
        ("mn_echo_harbor", 4) => [
            [13, 14, 15, 16],
            [13, 14, 17, 18],
            [17, 18, 19, 20],
            [17, 18, 21, 22],
        ][usize::from(site.q)],
        ("mn_echo_harbor", 0x44) => [
            [234, 233, 232, 231],
            [230, 229, 228, 227],
            [129, 130, 132, 133],
            [130, 131, 133, 134],
        ][usize::from(site.q)],
        ("mn_echo_shelter", 8) => {
            if high {
                [8, 12, 36, 37]
            } else {
                [36, 37, 38, 39]
            }
        }
        ("mn_echo_marais" | "mn_echo_fossil" | "mn_echo_depot", 4) => {
            if high {
                [5, 7, 3, 4]
            } else {
                [3, 4, 19, 20]
            }
        }
        ("mn_echo_ranger" | "mn_echo_depot", 0x14) => {
            if high {
                [5, 7, 3, 4]
            } else {
                [3, 4, 53, 54]
            }
        }
        _ => return None,
    })
}

pub(super) fn build(m: &mut Model, s: Site) {
    let frame = match s.atlas {
        "mn_echo_harbor" => SLATE,
        "mn_echo_fossil" | "mn_echo_marais" => TEAL,
        _ => DARK,
    };
    if s.id == 0x44 {
        if s.q < 2 {
            m.wall(TEAL, SLATE, BRASS)
        } else {
            // Twin enamel consoles beneath the two electrical notices.
            m.block([8., 4.2, 7.5], [15.98, 8.4, 14.], frame);
            m.block([8., 8.55, 7.55], [15.98, 0.53, 14.8], IVORY);
            m.block([8., 4.9, 14.66], [13., 4.7, 0.65], TEAL);
            m.block([8., 5.8, 15.16], [4.5, 0.6, 0.54], BRASS);
            m.block([8., 11., 4.], [13.4, 4.5, 5.8], INK);
            m.panel(
                [0., 0., 16., 16.],
                [
                    [1.3, 13.4, 6.96],
                    [1.3, 8.88, 10.1],
                    [14.7, 8.88, 10.1],
                    [14.7, 13.4, 6.96],
                ],
            );
            for (i, swatch) in [TEAL, BRASS, RED].into_iter().enumerate() {
                m.taper(
                    [3.4 + i as f32 * 2.25, 8.816, 12.4],
                    0.81,
                    0.7,
                    0.85,
                    6,
                    swatch,
                );
            }
            for x in [11.1, 13.1] {
                m.block([x, 9.05, 12.4], [0.86, 0.46, 2.65], INK);
                m.block(
                    [x, 9.45, if x < 12. { 11.8 } else { 13.1 }],
                    [1.24, 0.58, 0.66],
                    IVORY,
                );
            }
        }
        return;
    }
    // The taller back gallery steps down to a low, readable folio case.
    let high = s.q < 2;
    let height = if high { 21. } else { 10. };
    let offset = if high { 6. } else { 0. };
    let depth = if high { 10. } else { 13. };
    m.block(
        [8., height * 0.5, offset + 0.51],
        [15.96, height, 1.02],
        frame,
    );
    for x in [0.58, 15.42] {
        m.block(
            [x, height * 0.5, offset + depth * 0.5],
            [1.12, height, depth],
            frame,
        );
    }
    let courses = if high { 3 } else { 1 };
    for i in 0..=courses {
        let y = 0.68 + (height - 1.36) * i as f32 / courses as f32;
        m.block([8., y, offset + depth * 0.5], [14., 1.22, depth], OAK);
        m.block([8., y, offset + depth - 0.1], [13.72, 0.36, 0.18], BRASS);
        if i == courses {
            break;
        }
        let seed = (s.x + 3 * s.z) as usize + i * 11;
        for k in 0..7 {
            let pick = (seed + k * 3 + k / 3) % 7;
            let color = [RED, IVORY, TEAL, DARK, SLATE, BRASS, OAK][pick];
            let h = if high { 4.72 } else { 6.57 } - (pick % 3) as f32 * 0.41;
            let x = 2.32 + k as f32 * 1.89;
            let front = offset + depth - 0.48 - ((pick + i) % 4) as f32 * 0.23;
            m.block(
                [x, y + 0.61 + h * 0.5, front - 2.63],
                [1.71, h, 5.26],
                color,
            );
            m.block(
                [x, y + h - 0.32, front + 0.03],
                [1.5, 0.31, 0.09],
                if pick == 1 { RED } else { IVORY },
            );
        }
    }
    if !high {
        m.block([8., 10.06, 6.5], [15.98, 0.3, 13.], frame);
        m.print([0., 0., 16., 16.], [1., 0.7, 15., 12.3], 10.242);
    }
}
