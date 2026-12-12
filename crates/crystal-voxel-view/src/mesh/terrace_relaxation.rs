//! Grade unconstrained ground between fixed ledge levels. Most of the
//! connected rectangle consists of intact rows of four-neighbor cells.
//! Read those rows directly during the ordered Gauss-Seidel sweeps.

/// Keep the original right-then-down edge order. A contracted pair of
/// terraces can share many edges, each contributing separately to the grade.
fn boundaries(roots: &[usize], width: usize, mut visit: impl FnMut(usize, usize)) {
    for a in 0..roots.len() {
        if a % width + 1 < width && roots[a] != roots[a + 1] {
            visit(a, a + 1);
        }
        if a + width < roots.len() && roots[a] != roots[a + width] {
            visit(a, a + width);
        }
    }
}

#[derive(Clone, Copy)]
enum Run<'a> {
    Row {
        start: usize,
        north: usize,
        south: usize,
        len: usize,
    },
    Junction {
        id: usize,
        neighbors: &'a [usize],
        offset: f32,
    },
}

fn runs<'a>(
    starts: &[usize],
    neighbors: &'a [usize],
    offsets: &[f32],
    pinned: usize,
) -> Vec<Run<'a>> {
    let mut result = Vec::new();
    for (id, &offset) in offsets.iter().enumerate() {
        let adjacent = &neighbors[starts[id]..starts[id + 1]];
        if id == pinned || adjacent.is_empty() {
            continue;
        }
        if let &[north, west, east, south] = adjacent
            && offset == 0.
            && west + 1 == id
            && east == id + 1
        {
            if let Some(Run::Row {
                start,
                north: up,
                south: down,
                len,
            }) = result.last_mut()
                && *start + *len == id
                && *up + *len == north
                && *down + *len == south
            {
                *len += 1;
            } else {
                result.push(Run::Row {
                    start: id,
                    north,
                    south,
                    len: 1,
                });
            }
        } else {
            result.push(Run::Junction {
                id,
                neighbors: adjacent,
                offset,
            });
        }
    }
    result
}

pub(super) fn solve(
    roots: &[usize],
    potential: &[f32],
    width: usize,
    count: usize,
    pinned: usize,
) -> Vec<f32> {
    // Count shared edges first so one contiguous allocation replaces a
    // small heap allocation for every single cell of remote bypass ground.
    let mut starts = vec![0; count + 1];
    boundaries(roots, width, |a, b| {
        starts[roots[a] + 1] += 1;
        starts[roots[b] + 1] += 1;
    });
    for i in 1..=count {
        let previous = starts[i - 1];
        starts[i] += previous;
    }
    let mut cursor = starts[..count].to_vec();
    let mut neighbors = vec![0; starts[count]];
    let mut offsets = vec![0.; count];
    boundaries(roots, width, |a, b| {
        let (ra, rb) = (roots[a], roots[b]);
        neighbors[cursor[ra]] = rb;
        neighbors[cursor[rb]] = ra;
        cursor[ra] += 1;
        cursor[rb] += 1;
        offsets[ra] += potential[b] - potential[a];
        offsets[rb] += potential[a] - potential[b];
    });
    let mut base = vec![0_f32; count];
    let runs = runs(&starts, &neighbors, &offsets, pinned);
    for _ in 0..800 {
        let mut change = 0_f32;
        for &run in &runs {
            match run {
                Run::Row {
                    start,
                    north,
                    south,
                    len,
                } => {
                    // West is already updated. East is still the previous
                    // sweep's value. Preserve the original addition order.
                    let mut west = base[start - 1];
                    for k in 0..len {
                        let i = start + k;
                        let sum = base[north + k] + west + base[i + 1] + base[south + k];
                        // The zero offset also preserves the scalar sign
                        // of a sum that has underflowed to negative zero.
                        let next = (0. + sum) / 4.;
                        change = change.max((next - base[i]).abs());
                        base[i] = next;
                        west = next;
                    }
                }
                Run::Junction {
                    id,
                    neighbors,
                    offset,
                } => {
                    let sum = neighbors.iter().map(|&j| base[j]).sum::<f32>();
                    let next = (offset + sum) / neighbors.len() as f32;
                    change = change.max((next - base[id]).abs());
                    base[id] = next;
                }
            }
        }
        if change < 0.00001 {
            break;
        }
    }
    base
}

#[cfg(test)]
mod tests {
    use super::Run;

    // Original edge traversal and scalar sweeps. Keep this independent of
    // the packed adjacency and run detection to catch any reordering.
    fn scalar(
        roots: &[usize],
        potential: &[f32],
        width: usize,
        count: usize,
        pinned: usize,
    ) -> Vec<f32> {
        let height = roots.len() / width;
        let mut neighbors = vec![Vec::<usize>::new(); count];
        let mut rhs = vec![0.; count];
        for y in 0..height {
            for x in 0..width {
                let a = y * width + x;
                for b in [
                    (x + 1 < width).then_some(a + 1),
                    (y + 1 < height).then_some(a + width),
                ]
                .into_iter()
                .flatten()
                {
                    let (ra, rb) = (roots[a], roots[b]);
                    if ra == rb {
                        continue;
                    }
                    neighbors[ra].push(rb);
                    neighbors[rb].push(ra);
                    rhs[ra] += potential[b] - potential[a];
                    rhs[rb] += potential[a] - potential[b];
                }
            }
        }
        let mut base = vec![0.0_f32; count];
        for _ in 0..800 {
            let mut change = 0_f32;
            for i in 0..count {
                if i == pinned || neighbors[i].is_empty() {
                    continue;
                }
                let next = (rhs[i] + neighbors[i].iter().map(|&j| base[j]).sum::<f32>())
                    / neighbors[i].len() as f32;
                change = change.max((next - base[i]).abs());
                base[i] = next;
            }
            if change < 0.00001 {
                break;
            }
        }
        base
    }

    #[test]
    fn ordered_sweeps_match_scalar_grades_bit_for_bit() {
        let width = 47;
        let mut roots = Vec::<usize>::new();
        let mut potential = Vec::new();
        let mut count = 0;
        // Two long courses with a stair at one end. Repeated neighbors and
        // opposing offsets at their shared boundary must retain their weight.
        for y in 0..24 {
            for x in 0..width {
                let (root, level) = match (x, y) {
                    (8..=35, 4..=11) => (roots[2], if y < 7 { 1. } else { 0. }),
                    (8..=38, 12..=15) => (roots[4], if y < 14 { 0. } else { -1. }),
                    (36..=38, 10..=11) => (roots[4], 1.),
                    _ => {
                        count += 1;
                        (count - 1, 0.)
                    }
                };
                roots.push(root);
                potential.push(level);
            }
        }
        for pinned in [2, count / 2, count - 1] {
            let expected = scalar(&roots, &potential, width, count, pinned);
            let actual = super::solve(&roots, &potential, width, count, pinned);
            assert!(expected.iter().any(|v| v.abs() > 0.2));
            for (i, (a, b)) in expected.iter().zip(actual).enumerate() {
                assert_eq!(a.to_bits(), b.to_bits(), "level {i}, pin {pinned}");
            }
        }
    }

    #[test]
    fn regular_rows_pack_without_crossing_a_fixed_level() {
        let mut starts = vec![0; 769];
        let mut neighbors = Vec::new();
        for i in 257..511 {
            neighbors.extend([i - 256, i - 1, i + 1, i + 256]);
            starts[i + 1] = neighbors.len();
        }
        starts[512..].fill(neighbors.len());
        let runs = super::runs(&starts, &neighbors, &[0.; 768], 389);
        assert!(matches!(
            runs.as_slice(),
            [
                Run::Row {
                    start: 257,
                    len: 132,
                    ..
                },
                Run::Row {
                    start: 390,
                    len: 121,
                    ..
                }
            ]
        ));
    }
}
