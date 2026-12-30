//! One centerline for the outdoor Glacier Line and the passenger ride.
//!
//! Coordinates are 32-pixel metatiles east and south of Detroit Lakes.
//! The third coordinate is height above the map. The rail gauge occupies the
//! first three 8-pixel rows of the authored track blocks.

use std::collections::HashSet;
use std::sync::LazyLock;

/// Height in metatiles at which a gravel bank gives way to a bridge deck.
pub const BRIDGE_HEIGHT: f32 = 0.5;

/// Rail elevation in metatiles through the two granite bores at Staples.
pub const TUNNEL_HEIGHT: f32 = 1.;

/// Authored horizontal track blocks in service order, as
/// `[west, east_exclusive, row]` in global metatiles.
pub const PLATFORMS: [[i32; 3]; 5] = [
    [0, 11, 0],
    [34, 50, -12],
    [62, 71, 65],
    [106, 116, 133],
    [151, 164, 195],
];

/// Platform centers in service order, from Detroit Lakes to Winona.
pub const STATIONS: [[f32; 2]; 5] = [
    [6., 0.375],
    [41.5, -11.625],
    [66.5, 65.375],
    [110.5, 133.375],
    [157., 195.375],
];

/// Whether a track sample or span midpoint belongs to a raised station.
///
/// Uses the plan coordinates from [`path`], independent of height. The west
/// edge belongs to the platform and the east edge to the next span.
pub fn raised_platform([x, y, _]: [f32; 3]) -> bool {
    [PLATFORMS[0], PLATFORMS[2]]
        .into_iter()
        .any(|[west, east, row]| y == row as f32 + 0.375 && (west as f32..east as f32).contains(&x))
}

/// Track bed height above local terrain at a stop, in 32-pixel metatiles.
/// Excludes sleepers and the rail head.
///
/// # Panics
///
/// Panics if `index` is outside [`STATIONS`].
pub fn station_height(index: usize) -> f32 {
    let [x, y] = STATIONS[index];
    if raised_platform([x, y, 0.]) {
        VIADUCT
    } else {
        0.
    }
}

fn station_point(index: usize) -> [f32; 3] {
    let [x, y] = STATIONS[index];
    [x, y, station_height(index)]
}

/// Returns the northwest corner of a map on or overlooking the passenger
/// line, or `None` outside the corridor. Origins follow outdoor connections,
/// including their perpendicular offsets.
pub fn map_origin(map: &str) -> Option<[i32; 2]> {
    Some(match map {
        "MnDetroitLakesApproach" => [-24, 0],
        "MnDetroitLakes" => [0, 0],
        "MnR15C00R00" => [24, -3],
        "MnStaplesRailJunction" => [34, -13],
        "MnBrainerd" => [56, -3],
        "MnR06C00R00" => [51, 21],
        "MnR06C00R01" => [51, 45],
        "MnStCloud" => [47, 65],
        "MnR05C00R00" => [47, 83],
        "MnR05C00R01" => [47, 107],
        "MnR05C00R02" => [47, 131],
        "MnMississippiUpstreamWoodsC00R00" => [79, 65],
        "MnMississippiUpstreamWoodsC00R01" => [79, 89],
        "MnMississippiUpstreamWoodsC00R02" => [79, 113],
        "MnMississippiUpstreamWoodsC01R02" => [111, 113],
        "MnStPaul" => [106, 133],
        "MnMississippiLowerWoodsC00R00" => [146, 123],
        "MnMississippiLowerWoodsC00R01" => [146, 147],
        "MnMississippiLowerWoodsC00R02" => [146, 171],
        "MnMississippiConfluenceC03R00" => [142, 167],
        "MnMississippiWinonaMouth" => [151, 191],
        "MnR01C00R00" => [119, 192],
        "MnWinona" => [151, 195],
        _ => return None,
    })
}

/// Recognizes whole tree drawings in the raw regional sheets and the
/// corresponding canonical geometry sheets. Mixed blocks, boundary rocks,
/// doors, roads and water retain their native artwork.
pub fn forest(map: &str, sheet: &str, metatile: u16) -> bool {
    match map {
        // Shiner Narrows retains the old Kanto plots alongside the paired
        // hardwood / spruce drawings. The latter project to Johto in 3D.
        "MnR15C00R00" => matches!(
            (sheet, metatile),
            ("mn_shiner_narrows" | "kanto", 0x0f)
                | ("mn_shiner_narrows", 0xbb..=0xbd | 0xd8..=0xde | 0xe0 | 0xe5)
                | ("johto", 0x05)
        ),
        "MnStPaul" => matches!(sheet, "kanto_glacier_rail" | "kanto") && metatile == 0x0f,
        "MnWinona" => matches!(
            (sheet, metatile),
            ("johto_glacier_rail", 0x05 | 0x89) | ("johto", 0x05)
        ),
        "MnDetroitLakes" => {
            matches!(sheet, "mn_detroit_lakes_glacier_rail" | "johto") && metatile == 0x05
        }
        "MnStaplesRailJunction" => sheet == "johto_modern" && metatile == 0x05,
        "MnStCloud" => {
            matches!(
                sheet,
                "mn_outdoor_modern_stairs_glacier_rail" | "johto_modern"
            ) && metatile == 0x05
        }
        "MnBrainerd" | "MnR01C00R00" => {
            matches!(sheet, "mn_outdoor_johto_stairs" | "johto") && metatile == 0x05
        }
        "MnR06C00R00" => {
            matches!(sheet, "mn_outdoor_headwaters_stairs" | "johto") && metatile == 0x05
        }
        "MnR06C00R01" => matches!(sheet, "mn_headwaters" | "johto") && metatile == 0x05,
        _ => map_origin(map).is_some() && sheet == "johto" && metatile == 0x05,
    }
}

/// Returns whether to replace the whole tree block at `local` with cleared
/// ground. Coordinates are 8-pixel source tiles relative to the owning map.
/// Terrain collision, encounters and event positions remain authoritative.
pub fn clears_trees(map: &str, sheet: &str, metatile: u16, local: [i32; 2]) -> bool {
    if !forest(map, sheet, metatile) {
        return false;
    }
    let Some([x, y]) = map_origin(map) else {
        return false;
    };
    CLEARING.contains(&[x + local[0].div_euclid(4), y + local[1].div_euclid(4)])
}

// Sweep a 36-pixel radius along the entire line just once. Test the nearest
// point on the metatile, so even the outer edge of a bend has a full verge.
// Both sides of a connected map seam use the same global block coordinates.
static CLEARING: LazyLock<HashSet<[i32; 2]>> = LazyLock::new(|| {
    const RADIUS: f32 = 36. / 32.;
    let mut blocks = HashSet::new();
    for &[x, y, _] in path() {
        for row in (y - RADIUS).floor() as i32..=(y + RADIUS).floor() as i32 {
            let dy = y - y.clamp(row as f32, (row + 1) as f32);
            for col in (x - RADIUS).floor() as i32..=(x + RADIUS).floor() as i32 {
                let dx = x - x.clamp(col as f32, (col + 1) as f32);
                if dx * dx + dy * dy <= RADIUS * RADIUS {
                    blocks.insert([col, row]);
                }
            }
        }
    }
    blocks
});

/// Returns the rail centerline in travel order, including both end stops.
/// Adjacent points are at most one 8-pixel source tile apart.
pub fn path() -> &'static [[f32; 3]] {
    &LINE.points
}

/// Returns the distance from the west buffer at each sample of [`path`],
/// in metatiles along the track, including the rise and fall of grades.
pub fn distances() -> &'static [f32] {
    &LINE.lengths
}

/// Returns positions of the actual bridge supports along the track, in
/// the same units and order as [`distances`].
pub fn pier_distances() -> &'static [f32] {
    static PIERS: LazyLock<Vec<f32>> = LazyLock::new(|| {
        distances()
            .iter()
            .enumerate()
            .filter_map(|(i, &distance)| has_pier(i).then_some(distance))
            .collect()
    });
    &PIERS
}

/// Returns whether the sample at `index` in [`path`] carries a trestle pier.
/// Out-of-range indices have no support.
pub fn has_pier(index: usize) -> bool {
    if index == 0 || index >= path().len() - 1 {
        return false;
    }
    let [x, y, height] = path()[index];
    let plot = (x.floor() as i32, y.floor() as i32);
    if height < BRIDGE_HEIGHT || !pier_plot(plot) {
        return false;
    }
    // Choose the nearest sample that fits the entire stone plinth. On
    // the St. Cloud bend the closest center falls too near the north edge.
    let offset = |[u, v, _]: [f32; 3]| {
        let dx = u - (plot.0 as f32 + 0.5);
        let dy = v - (plot.1 as f32 + 0.5);
        if dx.abs().max(dy.abs()) <= 0.35 {
            dx.hypot(dy)
        } else {
            f32::INFINITY
        }
    };
    let distance = offset(path()[index]);
    distance < offset(path()[index - 1]) && distance <= offset(path()[index + 1])
}

/// Returns the unit vector from a roadside bearing toward its underpass,
/// in east/south map coordinates. Other spans have no roadside marker.
pub fn road_opening([x, y, _]: [f32; 3]) -> Option<[i32; 2]> {
    bank_direction((x.floor() as i32, y.floor() as i32))
}

fn bank_direction(plot: (i32, i32)) -> Option<[i32; 2]> {
    match plot {
        (56, 8) => Some([0, 1]),
        (56, 10) => Some([0, -1]),
        (58, 65) => Some([1, 0]),
        (60, 65) => Some([-1, 0]),
        _ => None,
    }
}

// All four collision quadrants at each abutment are walls.
fn pier_plot(plot: (i32, i32)) -> bool {
    bank_direction(plot).is_some()
        || matches!(
            plot,
            // Detroit gate and the two banks of the Staples approach.
            (10 | 15 | 20 | 24, 0)
            | (27, -1)
            | (29 | 55, -3)
            | (34 | 37 | 46 | 49, -12)
            // Brainerd and the Route 6 lake.
            | (56, 3 | 15 | 19)
            | (55, 24)
            | (53, 29 | 61)
            | (52, 33 | 36 | 47 | 51 | 55 | 58)
            | (70, 65)
            // Upper Mississippi woods.
            | (79, 66)
            | (82, 71 | 75 | 79 | 84 | 88 | 92 | 96 | 100 | 104 | 108 | 112 | 116)
            | (83, 120)
            | (86, 125)
            | (97, 132)
            // Union Depot and the St. Paul perimeter.
            | (106 | 114 | 118 | 122 | 126 | 130 | 134 | 138 | 142, 133)
            | (145, 135)
            // Lower river crossing and the Winona approach.
            | (147, 139 | 143 | 147 | 151 | 155 | 158 | 162 | 166 | 170 | 174 | 178 | 182 | 186 | 190)
            | (148, 194)
            | (152, 195)
        )
}

/// Returns the arc length in metatiles from the west buffer to a platform.
///
/// # Panics
///
/// Panics if `index` is outside [`STATIONS`].
pub fn station_distance(index: usize) -> f32 {
    LINE.stations[index]
}

/// Distances at the two level ends of the final descent. The train and
/// viaduct interpolate the banks' terrace heights across this entire run.
pub fn winona_descent() -> [f32; 2] {
    LINE.winona_descent
}

/// Samples the same three-dimensional track used by the terrain mesh.
/// Distances in metatiles clamp to the two buffers. NaN selects the west end.
pub fn sample(distance: f32) -> [f32; 3] {
    let i = LINE.lengths.partition_point(|&length| length < distance);
    if i == 0 {
        return LINE.points[0];
    }
    if i == LINE.points.len() {
        return LINE.points[i - 1];
    }
    if distance == LINE.lengths[i] {
        return LINE.points[i];
    }
    let start = LINE.lengths[i - 1];
    let t = (distance - start) / (LINE.lengths[i] - start);
    interpolate(LINE.points[i - 1], LINE.points[i], t)
}

struct Line {
    points: Vec<[f32; 3]>,
    lengths: Vec<f32>,
    stations: [f32; 5],
    winona_descent: [f32; 2],
}

fn separation(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

fn interpolate(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

// Keep all station tangents aligned to the 8-pixel tile boundaries.
// An extra subdivision on each grade accommodates the vertical component.
fn straight(points: &mut Vec<[f32; 3]>, end: [f32; 3]) {
    let start = *points.last().expect("a line begins at the west buffer");
    let grading = start[2] != end[2];
    let length = (end[0] - start[0]).hypot(end[1] - start[1]);
    let steps = (length * if grading { 8. } else { 4. }).ceil() as usize;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        points.push(interpolate(start, end, t));
    }
}

const VIADUCT: f32 = 2.5;
const EMBANKMENT: f32 = 0.22;

// Join level track with two parabolic vertical curves and a constant
// middle grade. Each end spends `ease` metatiles changing slope.
fn grade_height([start, end]: [f32; 2], length: f32, ease: f32, distance: f32) -> f32 {
    let slope = (end - start) / (length - ease);
    let remaining = length - distance;
    if distance < ease {
        start + slope * distance.powi(2) / (2. * ease)
    } else if remaining < ease {
        end - slope * remaining.powi(2) / (2. * ease)
    } else {
        end - slope * (remaining - 0.5 * ease)
    }
}

// These continuous runs of blocked tree plots can carry a low embankment.
// The ends are the two banks of each crossing, measured on the main axis
// of the run. Keep each grade level where it meets the bridge and the bed.
fn grade_woods([x, y, height]: [f32; 3]) -> [f32; 3] {
    let (along, start, end) = if (79.0..90.0).contains(&x) {
        if y < 87. {
            (y, 68., 85.) // Above the upper river.
        } else {
            (y, 88., 125.) // Down to the river meadows.
        }
    } else if (146.0..149.0).contains(&x) {
        if y < 160. {
            (y, 138., 159.) // East of St. Paul.
        } else {
            (y, 161., 190.) // South bank to the Route 1 bridge.
        }
    } else {
        return [x, y, height];
    };
    // Take half a block of the flat bed into each approach. This keeps
    // the existing pier sites while limiting the grade beside the river.
    let run = 6.5;
    let distance = (along - start).min(end - along).clamp(0., run);
    [
        x,
        y,
        grade_height([height, EMBANKMENT], run, 0.75, distance),
    ]
}

fn with_grades(points: Vec<[f32; 3]>) -> Vec<[f32; 3]> {
    let mut graded = Vec::with_capacity(points.len());
    for point in points.into_iter().map(grade_woods) {
        // Preserve each original horizontal sample. A slope can make the
        // three-dimensional step longer than a source tile.
        if let Some(&last) = graded.last()
            && separation(last, point) > 0.25
        {
            graded.push(interpolate(last, point, 0.5));
        }
        graded.push(point);
    }
    graded
}

// Cubic Bézier bends join the tangent at each end. The maximum derivative
// is bounded by three times the longest edge of the control polygon.
fn bend(points: &mut Vec<[f32; 3]>, a: [f32; 2], b: [f32; 2], end: [f32; 2]) {
    let start = *points.last().expect("a bend follows a tangent");
    let [a, b, end] = [a, b, end].map(|[x, y]| [x, y, start[2]]);
    let longest = separation(start, a)
        .max(separation(a, b))
        .max(separation(b, end));
    let steps = (12. * longest).ceil() as usize;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let left = interpolate(start, a, t);
        let middle = interpolate(a, b, t);
        let right = interpolate(b, end, t);
        points.push(interpolate(
            interpolate(left, middle, t),
            interpolate(middle, right, t),
            t,
        ));
    }
}

// Use plan distance so a bend's sample density cannot change the slope.
fn vertical_curve(approach: &mut [[f32; 3]], ease: f32) {
    let start = approach[0][2];
    let end = approach[approach.len() - 1][2];
    let plan = |[x, y, _]: [f32; 3], [u, v, _]: [f32; 3]| (x - u).hypot(y - v);
    let length: f32 = approach.array_windows().map(|&[a, b]| plan(a, b)).sum();
    let mut distance = 0.;
    for i in 0..approach.len() {
        if i > 0 {
            distance += plan(approach[i - 1], approach[i]);
        }
        approach[i][2] = grade_height([start, end], length, ease, distance);
    }
}

// Preserve the entire flat platform and every point in plan. The bounds
// are the first and last safe bridge positions along the eastward track.
fn intermediate_grades(points: &mut [[f32; 3]], station: usize, west: f32, east: f32) {
    let center = station_point(station);
    let stop = points
        .iter()
        .position(|&p| p == center)
        .expect("intermediate station on the line");
    let (approach, departure) = points.split_at_mut(stop);
    let start = approach
        .iter()
        .rposition(|p| p[0] < west)
        .expect("west span")
        + 1;
    let end = approach
        .iter()
        .rposition(|p| p[2] > center[2])
        .expect("west grade")
        + 1;
    vertical_curve(&mut approach[start..=end], 0.75);
    let start = departure
        .iter()
        .position(|p| p[2] > center[2])
        .expect("east grade")
        - 1;
    let end = departure
        .iter()
        .position(|p| p[0] > east)
        .expect("east span");
    vertical_curve(&mut departure[start..end], 0.75);
}

fn western_line() -> Vec<[f32; 3]> {
    // The gate roof is only four blocks beyond the stopping train. Carry
    // its deck straight across the entire Detroit Lakes terminal.
    let mut points = vec![[0., 0.375, VIADUCT]];
    straight(&mut points, station_point(0));
    straight(&mut points, [14., 0.375, VIADUCT]);
    // Keep the gate roof clear. Run down to the forest floor and use
    // the whole Route 15 bend to reach the lower of the two bridge levels.
    let west_bank = points.len() - 1;
    straight(&mut points, [21., 0.375, EMBANKMENT]);
    vertical_curve(&mut points[west_bank..], 1.25);
    straight(&mut points, [22., 0.375, EMBANKMENT]);
    let cutting = points.len() - 1;
    straight(&mut points, [25., 0.375, TUNNEL_HEIGHT]);
    bend(&mut points, [28., 0.375], [30., -1.625], [30., -4.625]);
    vertical_curve(&mut points[cutting..], 1.5);
    straight(&mut points, [30., -7.625, TUNNEL_HEIGHT]);
    bend(&mut points, [30., -9.875], [31.75, -11.625], [34., -11.625]);
    straight(&mut points, [39., -11.625, 0.]);
    straight(&mut points, [44., -11.625, 0.]);
    straight(&mut points, [50., -11.625, TUNNEL_HEIGHT]);
    bend(&mut points, [53., -11.625], [55.5, -9.125], [55.5, -6.125]);
    intermediate_grades(&mut points, 1, 32.25, 51.75);

    // Leave the last arch level through its projecting stones. Rise on the
    // bend to a full-height deck one block before the Brainerd underpass.
    bend(&mut points, [55.5, 0.], [56.5, 2.], [56.5, 7.]);
    let portal = points
        .iter()
        .rposition(|p| p[1] < -4.25)
        .expect("east bore")
        + 1;
    straight(&mut points, [56.5, 8., VIADUCT]);
    vertical_curve(&mut points[portal..], 1.5);
    straight(&mut points, [56.5, 10.5, VIADUCT]);
    let road = points.len() - 1;
    straight(&mut points, [56.5, 18., EMBANKMENT]);
    vertical_curve(&mut points[road..], 1.5);
    straight(&mut points, [56.5, 20., EMBANKMENT]);

    // Ease across the long forest reaches on both banks of the Route 6
    // lake. Preserve the high water crossing and St. Cloud's road opening.
    let woods = points.len() - 1;
    bend(&mut points, [56.5, 26.], [52.5, 29.], [52.5, 35.]);
    straight(&mut points, [52.5, 37., VIADUCT]);
    vertical_curve(&mut points[woods..], 2.);
    straight(&mut points, [52.5, 47., VIADUCT]);
    let lake = points.len() - 1;
    straight(&mut points, [52.5, 54., EMBANKMENT]);
    vertical_curve(&mut points[lake..], 1.25);
    straight(&mut points, [52.5, 55., EMBANKMENT]);
    let lodge = points.len() - 1;
    straight(&mut points, [52.5, 57.375, VIADUCT]);
    bend(&mut points, [52.5, 61.875], [56., 65.375], [60.5, 65.375]);
    let road = points
        .iter()
        .rposition(|p| p[0] <= 58.)
        .expect("north road");
    vertical_curve(&mut points[lodge..=road], 1.75);
    points
}

static LINE: LazyLock<Line> = LazyLock::new(|| {
    let mut points = western_line();
    // Stay on the north road deck through St. Cloud to the eastern bluff.
    straight(&mut points, station_point(2));
    straight(&mut points, [75., 65.375, VIADUCT]);

    // Span the eastern bluff, cross the upper river and follow the woods
    // above Route 5 to the back of Union Depot.
    bend(&mut points, [79.25, 65.375], [82.5, 68.625], [82.5, 72.875]);
    straight(&mut points, [82.5, 115., VIADUCT]);
    bend(&mut points, [82.5, 126.], [93., 133.375], [104., 133.375]);
    straight(&mut points, [108.5, 133.375, 0.]);
    straight(&mut points, [112.5, 133.375, 0.]);
    straight(&mut points, [116., 133.375, VIADUCT]);

    // Follow the north wall out of St. Paul. Cross the Mississippi on the
    // wooded bank, then turn east above Route 1 to the Winona river buffer.
    straight(&mut points, [140., 133.375, VIADUCT]);
    bend(
        &mut points,
        [144., 133.375],
        [147.5, 136.875],
        [147.5, 140.875],
    );
    straight(&mut points, [147.5, 190.125, VIADUCT]);
    let approach = points.len() - 1;
    // Half-tile samples carry the vertical curve ahead of the bend.
    points.extend((1..=14).map(|i| [147.5, 190.125 + i as f32 * 0.125, VIADUCT]));
    bend(
        &mut points,
        [147.5, 193.875],
        [149., 195.375],
        [151., 195.375],
    );
    straight(&mut points, [155., 195.375, 0.]);
    vertical_curve(&mut points[approach..], 0.625);
    let summit = points[approach];
    straight(&mut points, [164., 195.375, 0.]);

    // Start down on the bend into Union Depot.
    intermediate_grades(&mut points, 3, 101., 119.5);

    let points = with_grades(points);
    let mut lengths = Vec::with_capacity(points.len());
    lengths.push(0.);
    let mut distance = 0.;
    for pair in points.windows(2) {
        distance += separation(pair[0], pair[1]);
        lengths.push(distance);
    }
    let stations = std::array::from_fn(|i| {
        let center = station_point(i);
        let index = points
            .iter()
            .position(|&p| p == center)
            .expect("each station has a level sample at the platform center");
        lengths[index]
    });
    let summit_index = points
        .iter()
        .position(|&point| point == summit)
        .expect("grading preserves the river summit");
    Line {
        winona_descent: [lengths[summit_index], stations[4] - 2.],
        points,
        lengths,
        stations,
    }
});

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{EMBANKMENT, LINE, PLATFORMS, STATIONS, TUNNEL_HEIGHT, VIADUCT};

    #[test]
    fn elevated_stations_carry_the_crossing_deck_through_the_whole_stop() {
        for &[x, y, height] in super::path() {
            if x <= 14. || (58.0..=75.).contains(&x) {
                assert_eq!(height, VIADUCT, "grade on station deck at {x}, {y}");
            }
        }
        for (index, &[west, east, row]) in PLATFORMS.iter().enumerate() {
            let raised = matches!(index, 0 | 2);
            let height = if raised { VIADUCT } else { 0. };
            assert_eq!(super::station_height(index), height);
            let y = row as f32 + 0.375;
            let on_platform = |x| super::raised_platform([x, y, height]);
            assert!(!on_platform(west as f32 - 0.125));
            assert_eq!(on_platform(west as f32), raised);
            assert_eq!(on_platform(east as f32 - 0.125), raised);
            assert!(!on_platform(east as f32));
            assert!(!super::raised_platform([west as f32, y + 1., height]));
        }
    }

    #[test]
    fn every_approach_limits_the_grade_and_the_change_in_slope() {
        let mut previous = 0.;
        for &[a, b] in super::path().array_windows() {
            let run = (b[0] - a[0]).hypot(b[1] - a[1]);
            let slope = (b[2] - a[2]) / run;
            assert!(slope.abs() < 0.41, "grade {slope} at {a:?}");
            assert!((slope - previous).abs() < 0.14, "sharp join at {a:?}");
            previous = slope;
        }
    }

    #[test]
    fn platform_grades_ease_at_both_ends_and_keep_the_road_open() {
        // Check the actual sampled alignment, including the portions of
        // each bend that carry the approach on to the high bridge.
        for (west, east, rising, limit, deck) in [
            (32.25, 39., false, 0.17, TUNNEL_HEIGHT),
            (44., 51.75, true, 0.15, TUNNEL_HEIGHT),
            (101., 108.5, false, 0.39, VIADUCT),
            (112.5, 119.5, true, 0.41, VIADUCT),
        ] {
            let run = super::path()
                .iter()
                .copied()
                .filter(|p| (west..=east).contains(&p[0]))
                .collect::<Vec<_>>();
            let mut slope = 0.;
            let mut rise = 0.;
            for &[a, b] in run.array_windows() {
                let height = if rising { b[2] - a[2] } else { a[2] - b[2] };
                let grade = height / (b[0] - a[0]).hypot(b[1] - a[1]);
                assert!((0.0..limit).contains(&grade), "grade {grade} at {a:?}");
                assert!((grade - slope).abs() < 0.22, "sharp join at {a:?}");
                slope = grade;
                rise += height;
            }
            assert!((rise - deck).abs() < 0.001 && slope < 0.13);
        }
        for &[x, y, height] in super::path() {
            if (59.0..=60.).contains(&x) && y > 64. {
                assert_eq!(height, VIADUCT, "St. Cloud north road at {x}");
            }
        }
    }

    #[test]
    fn staples_bores_are_level_and_brainerd_climbs_across_the_bend() {
        let mut last_grade = 0.;
        let mut bores = [0, 0];
        for &[a, b] in super::path().array_windows() {
            let [x, y, height] = a;
            if !(14.0..58.5).contains(&x) {
                continue;
            }
            if y <= -4.625 && !(32.25..51.75).contains(&x) {
                assert_eq!(height, TUNNEL_HEIGHT, "tilted bore at {a:?}");
                bores[usize::from(x > 51.)] += 1;
            }
            if (8.0..=10.5).contains(&y) || (37.0..=47.).contains(&y) {
                assert_eq!(height, VIADUCT, "lost clearance at {a:?}");
            }
            let grade = (b[2] - height) / (b[0] - x).hypot(b[1] - y);
            let limit = if x >= 51.75 && y <= 8. {
                0.145
            } else if (20.0..37.).contains(&y) {
                0.15
            } else if x >= 22. && y < 8. {
                0.17
            } else {
                0.4
            };
            assert!(grade.abs() < limit, "grade {grade} at {a:?}");
            assert!((grade - last_grade).abs() < 0.05, "abrupt bank at {a:?}");
            last_grade = grade;
        }
        assert!(bores.into_iter().all(|samples| samples > 16));
    }

    #[test]
    fn winona_descends_smoothly_from_the_river_to_the_level_platform() {
        let mut grade = 0.;
        let mut samples = 0;
        for &[a, b] in super::path().array_windows() {
            if a[1] < 190.125 || a[0] >= 155. {
                continue;
            }
            let run = (b[0] - a[0]).hypot(b[1] - a[1]);
            let slope = (a[2] - b[2]) / run;
            assert!((0.0..0.24).contains(&slope), "grade at {a:?} is {slope}");
            assert!((slope - grade).abs() < 0.065, "abrupt grade at {a:?}");
            grade = slope;
            samples += 1;
        }
        assert!(samples > 40 && grade < 0.025);
        let [top, foot] = super::winona_descent().map(super::sample);
        assert_eq!(top, [147.5, 190.125, VIADUCT]);
        assert_eq!(foot, [155., 195.375, 0.]);
        assert!(
            super::path().iter().enumerate().any(|(i, p)| {
                p[0].floor() == 152. && p[1].floor() == 195. && super::has_pier(i)
            })
        );
    }

    #[test]
    fn clearing_crosses_the_detroit_seam_and_owns_complete_tree_plots() {
        for (map, sheets, block, x, y) in [
            (
                "MnDetroitLakes",
                ["mn_detroit_lakes_glacier_rail", "johto"],
                5,
                23,
                0,
            ),
            ("MnR15C00R00", ["mn_shiner_narrows", "kanto"], 0x0f, 0, 2),
            ("MnR15C00R00", ["mn_shiner_narrows", "kanto"], 0x0f, 0, 3),
            ("MnR15C00R00", ["mn_shiner_narrows", "kanto"], 0x0f, 0, 4),
            ("MnWinona", ["johto_glacier_rail", "johto"], 5, 2, 1),
        ] {
            for sheet in sheets {
                for i in 0..16 {
                    let local = [x * 4 + i % 4, y * 4 + i / 4];
                    assert!(
                        super::clears_trees(map, sheet, block, local),
                        "{map} {local:?}"
                    );
                }
            }
        }
        assert!(super::clears_trees(
            "MnWinona",
            "johto_glacier_rail",
            0x89,
            [4, 4]
        ));
        for (sheet, block) in [("mn_shiner_narrows", 0xde), ("johto", 0x05)] {
            assert!(super::clears_trees("MnR15C00R00", sheet, block, [0, 8]));
            assert!(!super::clears_trees("MnR15C00R00", sheet, block, [0, 4]));
        }
        assert!(!super::clears_trees("MnR15C00R00", "mn_shiner_narrows", 0xdf, [0, 8]));
        assert!(!super::clears_trees("MnR15C00R00", "kanto", 0x0f, [0, 4]));
        assert!(!super::clears_trees("MnStPaul", "kanto", 0x13, [80, 0]));
        assert!(!super::clears_trees("MnBrainerd", "johto", 1, [0, 48]));
        assert!(!super::clears_trees("MnR06C00R00", "johto", 0x35, [4, 76]));
        assert!(!super::clears_trees(
            "GoldenrodCity",
            "johto_modern",
            5,
            [0, 0]
        ));
        assert!(!super::clears_trees("MnDetroitLakes", "johto", 8, [48, 0]));
    }

    #[test]
    fn cleared_woods_descend_to_ballast_and_crossings_stay_high() {
        for (x, y, height) in [
            (12, 0, VIADUCT),
            (13, 0, VIADUCT),
            (21, 0, EMBANKMENT),
            (56, 9, VIADUCT),
            (56, 18, EMBANKMENT),
            (52, 42, VIADUCT),
            (52, 54, EMBANKMENT),
            (59, 65, VIADUCT),
            (82, 77, EMBANKMENT),
            (82, 86, VIADUCT),
            (82, 102, EMBANKMENT),
            (147, 150, EMBANKMENT),
            (147, 160, VIADUCT),
            (147, 181, EMBANKMENT),
        ] {
            let samples = super::path()
                .iter()
                .filter(|p| p[0].floor() as i32 == x && p[1].floor() as i32 == y);
            assert!(samples.clone().count() > 0, "missing plot {x},{y}");
            for point in samples {
                assert!(
                    (point[2] - height).abs() < 0.0001,
                    "wrong grade at {point:?}"
                );
            }
        }
    }

    #[test]
    fn every_track_column_meets_its_platform_at_the_native_gauge() {
        let stations = [
            ("MnDetroitLakes", [0, 0]),
            ("MnStaplesRailJunction", [0, 1]),
            ("MnStCloud", [15, 0]),
            ("MnStPaul", [0, 0]),
            ("MnWinona", [0, 0]),
        ];
        for (i, (map, [x, y])) in stations.into_iter().enumerate() {
            let [west, east, row] = PLATFORMS[i];
            assert_eq!(super::map_origin(map), Some([west - x, row - y]));
            for column in west * 4..=east * 4 {
                let sample = [column as f32 / 4., row as f32 + 0.375];
                assert!(
                    super::path().iter().any(|p| p[..2] == sample),
                    "{map} column {column}"
                );
            }
            let [cx, cy] = STATIONS[i];
            let distance = super::station_distance(i);
            for offset in [-2., 0., 2.] {
                assert_eq!(
                    super::sample(distance + offset),
                    [cx + offset, cy, super::station_height(i)],
                    "{map}"
                );
            }
        }
    }

    #[test]
    fn arc_length_runs_continuously_through_all_four_legs_in_both_directions() {
        let path = super::path();
        assert_eq!(super::sample(-1.), [0., 0.375, VIADUCT]);
        assert_eq!(super::sample(f32::INFINITY), [164., 195.375, 0.]);
        assert!(LINE.stations.windows(2).all(|pair| pair[0] < pair[1]));
        for (i, pair) in path.windows(2).enumerate() {
            let step = super::separation(pair[0], pair[1]);
            assert!(step > 0. && step <= 0.25, "step {i} spans {step}");
            assert!((0.0..=VIADUCT).contains(&pair[0][2]));
            assert_eq!(super::sample(LINE.lengths[i]), pair[0]);
            let halfway = super::sample((LINE.lengths[i] + LINE.lengths[i + 1]) * 0.5);
            let expected = super::interpolate(pair[0], pair[1], 0.5);
            assert!(super::separation(halfway, expected) < 0.0001);
        }
        for [start, stop] in LINE.stations.array_windows::<2>() {
            for (a, b) in [(*start, *stop), (*stop, *start)] {
                let length = (b - a).abs();
                let steps = (length * 8.).ceil() as usize;
                let mut last = super::sample(a);
                for i in 1..=steps {
                    let next = super::sample(a + (b - a) * i as f32 / steps as f32);
                    let travel = super::separation(next, last);
                    assert!(
                        (0.12..0.126).contains(&travel),
                        "unexpected motion {travel}"
                    );
                    last = next;
                }
            }
        }
    }

    #[test]
    fn supports_keep_clear_of_roads_lake_and_river() {
        let mut plots = BTreeSet::new();
        let mut low = BTreeSet::new();
        for (i, &[x, y, z]) in super::path().iter().enumerate() {
            let plot = (x.floor() as i32, y.floor() as i32);
            if z < super::BRIDGE_HEIGHT && super::pier_plot(plot) {
                low.insert(plot);
            }
            if !super::has_pier(i) {
                continue;
            }
            assert!(plots.insert(plot), "duplicate pier at {plot:?}");
            assert!(z >= super::BRIDGE_HEIGHT, "pier height at {plot:?}");
            assert!((0.15..=0.85).contains(&x.rem_euclid(1.)), "pier x {x}");
            assert!((0.15..=0.85).contains(&y.rem_euclid(1.)), "pier y {y}");
        }
        assert!(!super::has_pier(usize::MAX));
        for post in [(58, 65), (60, 65), (56, 8), (56, 10)] {
            assert!(plots.contains(&post), "missing road abutment at {post:?}");
        }
        let bearings = super::pier_distances();
        assert_eq!(bearings.len(), plots.len());
        assert!(bearings.windows(2).all(|pair| pair[0] < pair[1]));
        for &distance in bearings {
            let [x, y, z] = super::sample(distance);
            assert!(plots.contains(&(x.floor() as i32, y.floor() as i32)));
            assert!(z >= super::BRIDGE_HEIGHT);
        }
        for x in 0..164 {
            for y in -12..196 {
                assert_eq!(
                    plots.contains(&(x, y)) || low.contains(&(x, y)),
                    super::pier_plot((x, y)),
                    "plot {x},{y}"
                );
            }
        }
        for plot in [
            (12, 0),
            (13, 0),
            (56, 9),
            (59, 65),
            (52, 42),
            (82, 86),
            (147, 160),
        ] {
            assert!(!plots.contains(&plot), "pier on road or water at {plot:?}");
        }
    }
}
