//! Coordinates shared by the pixel and model renderers at outdoor map edges.
//! All distances use the source's eight-pixel grid, independent of the camera.

/// A common edge, ordered west to east or north to south.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Join {
    /// Index of the coordinate perpendicular to the edge.
    pub axis: usize,
    /// First point of the overlap in the connected map grid.
    pub start: [i32; 2],
    /// Length of the overlap, excluding the far endpoint.
    pub length: i32,
    /// Index of the western or northern map in the input pair.
    pub first: usize,
}

impl Join {
    /// Find the shared line of two rectangles. Overlaps, gaps and corners
    /// alone are not connections.
    pub fn between(origins: [[i32; 2]; 2], sizes: [[i32; 2]; 2]) -> Option<Self> {
        let [a, b] = origins;
        let start = [a[0].max(b[0]), a[1].max(b[1])];
        let span: [i32; 2] = std::array::from_fn(|i| {
            (a[i] + sizes[0][i]).min(b[i] + sizes[1][i]) - start[i]
        });
        let (axis, length) = match span {
            [0, h] if h > 0 => (0, h),
            [w, 0] if w > 0 => (1, w),
            _ => return None,
        };
        Some(Self { axis, start, length, first: usize::from(a[axis] > b[axis]) })
    }

    /// Return a grid position given signed distance across the edge and
    /// distance along it, measured from the start of the common span.
    pub fn point(self, across: i32, along: i32) -> [i32; 2] {
        let mut p = self.start;
        p[self.axis] += across;
        p[1 - self.axis] += along;
        p
    }

    /// A stand spans several trees, with smaller breaks inside it. Key the
    /// variation to the two maps and their common origin so crossing the
    /// boundary cannot move a pocket of trees.
    pub fn seed(self, names: [&str; 2]) -> u32 {
        names[self.first].bytes().chain(names[1 - self.first].bytes())
            .fold(self.axis as u32, |h, b| (h ^ u32::from(b)).wrapping_mul(16777619))
    }
}

/// Stable variation for one planting in the shared grid.
pub fn variation(seed: u32, across: i32, along: i32) -> u32 {
    let h = seed ^ (across as u32).wrapping_mul(0x9e37_79b9)
        ^ (along as u32).wrapping_mul(0x85eb_ca6b);
    let h = (h ^ (h >> 16)).wrapping_mul(0x7feb_352d);
    h ^ (h >> 15)
}
