//! Indexed 16×16 art. A palette is shared by all six poses of one actor.
use super::outfits::Stride;
use super::{Design, bug_catcher, civilian_looks, duty, heads, outfits, resident_looks, route_looks};

/// The three drawings in a walking bank. Right-facing profiles mirror left.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Front,
    Back,
    Profile,
}

pub(super) struct Canvas(pub(super) [[u8; 16]; 16]);

impl Canvas {
    pub(super) fn layer(&mut self, x: usize, y: usize, rows: &[&str]) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, ink) in row.bytes().enumerate() {
                if ink != b'.' {
                    self.0[y + dy][x + dx] = ink;
                }
            }
        }
    }
}

// A cool shadow keeps dark fabrics distinct from the outline. The light
// plane takes a little warmth from the sun even on blue or gray outfits.
fn mix(base: u32, tint: u32, weight: u32) -> u32 {
    let mut color = 0;
    for shift in [0, 8, 16] {
        let a = (base >> shift) & 255;
        let b = (tint >> shift) & 255;
        color |= ((a * (100 - weight) + b * weight) / 100) << shift;
    }
    color
}

pub(super) fn palette(d: &Design, skin: Option<[u32; 3]>) -> [[u8; 4]; 128] {
    let mut colors = [[0; 4]; 128];
    let mut paint = |ink: u8, color: u32| {
        let [_, r, g, b] = color.to_be_bytes();
        colors[usize::from(ink)] = [r, g, b, 255];
    };
    for (&[shadow, mid, light], color) in [
        (b"Ssl", d.skin),
        (b"Hhi", d.hair_color),
        (b"Ccv", d.top),
        (b"Aat", d.accent),
        (b"TzZ", d.trim),
        (b"Ddu", d.bottom),
        (b"Rro", d.boots),
    ] {
        paint(
            shadow,
            mix(color, if mid == b's' { 0x8c233b } else { 0x170e39 }, 47),
        );
        paint(mid, color);
        paint(light, mix(color, 0xffefd8, 36));
    }
    paint(b'j', mix(d.hair_color, 0xedf6ff, 67));
    paint(b'k', mix(d.boots, 0xfff4d8, 62));
    paint(b'f', mix(d.hair_color, 0x251332, 58));
    paint(b'y', mix(d.trim, 0xfff8ea, 72));
    for (ink, color) in [
        (b'#', 0x130e2b),
        (b'w', 0xfffafa),
        (b'q', 0xa6abc9),
        (b'n', 0x293153),
        (b'g', 0xffc34e),
        (b'p', 0xe5464b),
        (b'b', mix(skin.map_or(d.skin, |tones| tones[1]), 0xe45960, 55)),
        (b'e', 0x864833),
        (b'm', 0x79d5f2),
    ] {
        paint(ink, color);
    }
    if super::team_ice_source(d.source).is_some() {
        paint(b'm', 0xd4b879);
        // Read the shared chibi outline exactly like the rest of the cast;
        // the olive/tan shadows are warm charcoal, not muddy purple.
        paint(b'n', 0x34372e);
        paint(b'#', 0x130e2b);
        let coat=if d.source=="mn_portrait_ice_enforcer" {0x4a5a20} else {d.top};
        for (shadow, mid, light,color) in [
            (b'H',b'h',b'i',d.hair_color), (b'C',b'c',b'v',coat),
            (b'T',b'z',b'Z',d.trim), (b'D',b'd',b'u',d.bottom),
            (b'R',b'r',b'o',d.boots), (b'A',b'a',b't',d.accent),
        ] {
            paint(shadow,mix(color,0x23241f,47));
            paint(mid,color);
            paint(light,mix(color,0xffefd8,36));
        }
        paint(b'S',mix(d.skin,0x754b38,38));
        paint(b'e',mix(d.skin,0x4f352c,64));
    }
    if d.source == bug_catcher::ID {
        for (ink, color) in bug_catcher::INKS {
            paint(ink, color);
        }
    }
    if let Some(colors) = skin {
        for (ink, color) in (*b"Ssl").into_iter().zip(colors) {
            paint(ink, color);
        }
    }
    colors
}

impl Design {
    /// Field-only civilian wardrobes retain the behavior and equipment of the
    /// original occupation, while their stable source IDs keep art caches
    /// and Guide identities independent.
    pub fn semantic_source(&self) -> &str {
        self.source
            .split_once("_wardrobe_")
            .map_or(self.source, |(role, _)| role)
    }

    pub(super) fn small_frame(&self) -> bool {
        self.height < 1.22
    }

    /// Return six RGBA8 frames in field sheet order. Down, up and left
    /// at rest are followed by their contact poses. Right mirrors left.
    /// Optional skin inks replace only shadow, midtone and highlight (0xRRGGBB).
    pub fn walking_sheet(&self, skin: Option<[u32; 3]>) -> [[u8; 1024]; 6] {
        let inks = palette(self, skin);
        std::array::from_fn(|index| {
            let facing = [Facing::Front, Facing::Back, Facing::Profile][index % 3];
            let stride = if index < 3 {
                Stride::Idle
            } else {
                Stride::First
            };
            self.frame(&inks, facing, stride)
        })
    }

    /// Opposite footfalls in down, up order. Hats, badges and props stay
    /// on their original side while the arms and legs change places.
    /// Use the same optional skin inks as in [`Self::walking_sheet`].
    pub fn alternate_strides(&self, skin: Option<[u32; 3]>) -> [[u8; 1024]; 2] {
        let inks = palette(self, skin);
        [Facing::Front, Facing::Back].map(|facing| self.frame(&inks, facing, Stride::Second))
    }

    fn frame(&self, inks: &[[u8; 4]; 128], facing: Facing, stride: Stride) -> [u8; 1024] {
        let mut canvas = Canvas([[b'.'; 16]; 16]);
        if self.source == bug_catcher::ID {
            bug_catcher::draw(&mut canvas, facing, stride);
        } else if !super::ice_uniform::draw(&mut canvas, self, facing, stride) {
            outfits::draw(&mut canvas, self, facing, stride);
            heads::draw(&mut canvas, self, facing);
            if self.source.starts_with("mn_duty_") {
                duty::uniform(&mut canvas, self, facing);
            }
            route_looks::draw(&mut canvas, self, facing, stride);
            resident_looks::draw(&mut canvas, self, facing, stride);
            civilian_looks::draw(&mut canvas, self, facing);
            super::ranger_looks::draw(&mut canvas, self, facing);
            if self.small_frame() {
                // Let the chin cover the collar. Keep the same shoe line and
                // the full width of hats and pigtails.
                canvas.0.copy_within(0..10, 1);
                canvas.0[0].fill(b'.');
            }
        }
        let mut rgba = [0; 1024];
        for (pixel, &ink) in rgba
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(canvas.0.as_flattened())
        {
            *pixel = inks[usize::from(ink)];
            debug_assert!(ink == b'.' || pixel[3] != 0, "unknown walking ink {ink}");
        }
        rgba
    }
}
