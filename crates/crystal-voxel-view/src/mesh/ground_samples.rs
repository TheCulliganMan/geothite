//! Ground donors for one resolved terrain grid. A meadow can have thousands
//! of cutouts asking for the same few samples from the composited texture.

use std::collections::HashMap;

use crystal_render_api::{VisualTile, VisualTileSource};

use crate::profile::{CellShape, SolidKind};

// A tile number can refer to different artwork on a connected map. Only
// these sheets require dry ground from the same native atlas.
pub(super) fn native_slot(source: &VisualTileSource) -> Option<usize> {
    match source.tileset_id.as_ref() {
        "johto" => Some(0),
        "johto_modern" => Some(1),
        "kanto" => Some(2),
        _ => None,
    }
}

#[derive(Default)]
struct TileSamples {
    first_flat: Option<usize>,
    dry: Option<usize>,
    relief: Option<usize>,
    native: [Option<usize>; 3],
    regional_bloom: HashMap<std::sync::Arc<str>, usize>,
}

#[derive(Default)]
pub(super) struct GroundSamples {
    by_tile: HashMap<u16, TileSamples>,
    pub(super) waterfall: Option<usize>,
}

impl GroundSamples {
    /// Scan the grid once. Store indices into the original slices, keeping
    /// coordinate order even when the frame supplied its tiles out of order.
    pub(super) fn new(cells: &[&VisualTile], shapes: &[CellShape]) -> Self {
        let mut samples = Self::default();
        let position = |i: usize| (cells[i].row, cells[i].column);
        let native_rank = |i: usize| {
            // A level plane is as good as a flat tile. Use a bank cap only
            // when neither is available in the same sheet.
            (
                matches!(shapes[i], CellShape::RaisedTop { .. }),
                position(i),
            )
        };
        for (i, (cell, shape)) in cells.iter().zip(shapes).enumerate() {
            let tile = cell.source.tile_index;
            let earlier = |slot: &mut Option<usize>| {
                if slot.is_none_or(|old| position(i) < position(old)) {
                    *slot = Some(i);
                }
            };
            let samples_for_tile = match shape {
                CellShape::Flat
                | CellShape::RaisedTop {
                    solid: SolidKind::Bank,
                    ..
                } => {
                    let entry = samples.by_tile.entry(tile).or_default();
                    earlier(&mut entry.relief);
                    earlier(&mut entry.dry);
                    if matches!(shape, CellShape::Flat) {
                        entry.first_flat.get_or_insert(i);
                        if tile == 0x14
                            && matches!(cell.source.tileset_id.as_ref(), "cave" | "dark_cave")
                        {
                            earlier(&mut samples.waterfall);
                        }
                    }
                    entry
                }
                CellShape::Water => {
                    earlier(&mut samples.by_tile.entry(tile).or_default().relief);
                    if tile == 0x14 {
                        earlier(&mut samples.waterfall);
                    }
                    continue;
                }
                CellShape::PlaneAt { height: 0. } => samples.by_tile.entry(tile).or_default(),
                _ => continue,
            };
            // Only exact reviewed private flower families can borrow these
            // ground donors. Keep the original bank and level floor; a
            // connected bank's same glyph number is not the same artwork.
            if crate::flower::regional_flower_family(cell.source.tileset_id.as_ref())
                .is_some_and(|(_, ground)| ground == tile)
                && matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
            {
                let bank = &cell.source.tileset_id;
                if samples_for_tile
                    .regional_bloom
                    .get(bank)
                    .is_none_or(|&old| position(i) < position(old))
                {
                    samples_for_tile.regional_bloom.insert(bank.clone(), i);
                }
            }
            if let Some(slot) = native_slot(&cell.source) {
                let sample = &mut samples_for_tile.native[slot];
                if sample.is_none_or(|old| native_rank(i) < native_rank(old)) {
                    *sample = Some(i);
                }
            }
        }
        samples
    }

    /// Admission uses the unmodified grid. Flattening one clipped shape
    /// must not provide new evidence to admit another shape in this pass.
    pub(super) fn flatten_unsupported(cells: &[&VisualTile], shapes: &mut [CellShape]) {
        let initial = Self::new(cells, shapes);
        for (cell, shape) in cells.iter().zip(shapes) {
            let supported = match *shape {
                CellShape::FacadeBand {
                    ground_tile_index, ..
                }
                | CellShape::Cutout {
                    ground_tile_index, ..
                } => initial
                    .by_tile
                    .get(&ground_tile_index)
                    .is_some_and(|samples| {
                        let regional = crate::flower::flower_shape(&cell.source).is_some()
                            && crate::flower::regional_flower_family(
                                cell.source.tileset_id.as_ref(),
                            )
                            .is_some_and(|(_, ground)| ground == ground_tile_index);
                        if regional {
                            samples.regional_bloom.contains_key(&cell.source.tileset_id)
                        } else {
                            samples.first_flat.is_some()
                                && native_slot(&cell.source)
                                    .is_none_or(|slot| samples.native[slot].is_some())
                        }
                    }),
                CellShape::Relief {
                    ground_tile_index, ..
                }
                | CellShape::FloatingRelief {
                    ground_tile_index, ..
                } => initial
                    .by_tile
                    .get(&ground_tile_index)
                    .is_some_and(|samples| samples.relief.is_some()),
                _ => continue,
            };
            if !supported {
                *shape = CellShape::Flat;
            }
        }
    }

    pub(super) fn ground(&self, tile: u16, source: &VisualTileSource) -> Option<usize> {
        if crate::flower::regional_flower_family(source.tileset_id.as_ref())
            .is_some_and(|(_, ground)| ground == tile)
            && crate::flower::flower_shape(source).is_some()
        {
            return self
                .by_tile
                .get(&tile)?
                .regional_bloom
                .get(&source.tileset_id)
                .copied();
        }
        if let Some(slot) = native_slot(source) {
            return self.by_tile.get(&tile)?.native[slot];
        }
        let sample = self.by_tile.get(&tile).and_then(|entry| entry.dry);
        trace_missing(sample, "authored_ground_cell");
        sample
    }

    /// Forest and indoor flowers historically use the first flat donor in
    /// frame order. Never lift those blooms onto a bank during a refresh.
    pub(super) fn flower(&self, tile: u16, source: &VisualTileSource) -> Option<usize> {
        let entry = self.by_tile.get(&tile)?;
        if crate::flower::regional_flower_family(source.tileset_id.as_ref())
            .is_some_and(|(_, ground)| ground == tile)
            && crate::flower::flower_shape(source).is_some()
        {
            return entry.regional_bloom.get(&source.tileset_id).copied();
        }
        match native_slot(source) {
            Some(slot) => entry.native[slot],
            None => entry.first_flat,
        }
    }

    pub(super) fn relief(&self, tile: u16) -> Option<usize> {
        let sample = self.by_tile.get(&tile).and_then(|entry| entry.relief);
        trace_missing(sample, "authored_relief_base_cell");
        sample
    }
}

fn trace_missing(sample: Option<usize>, label: &str) {
    if sample.is_none() && std::env::var_os("CRYSTAL_VOXEL_TRACE_GROUND").is_some() {
        eprintln!(
            "{label} missing sample: {}",
            std::backtrace::Backtrace::force_capture()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::GroundSamples;
    use crate::mesh::tests as fixture;
    use crate::profile::{CellShape, SolidKind};

    #[test]
    fn native_and_legacy_samples_respect_distinct_donor_orders() {
        let source = fixture::source_with_tile(1, 0, 0, 5);
        let frame = fixture::frame(3, 2, vec![source.clone(); 6]);
        let cells = frame.tiles.iter().rev().collect::<Vec<_>>();
        let shapes = [
            CellShape::Flat,
            CellShape::Flat,
            CellShape::PlaneAt { height: 0. },
            CellShape::PlaneAt { height: 4. },
            CellShape::RaisedTop {
                height: 8.,
                solid: SolidKind::Bank,
            },
            CellShape::Water,
        ];
        let samples = GroundSamples::new(&cells, &shapes);
        assert_eq!(samples.ground(5, &source), Some(2));
        assert_eq!(samples.flower(5, &source), Some(2));
        let mut forest = source;
        forest.tileset_id = "forest".into();
        assert_eq!(samples.ground(5, &forest), Some(4));
        assert_eq!(samples.flower(5, &forest), Some(0));
        assert_eq!(samples.relief(5), Some(5));
        assert_eq!(samples.waterfall, None);
    }

    #[test]
    fn private_bloom_donors_never_cross_banks_or_raise_a_native_floor() {
        let mut flower = fixture::source_with_tile(4, 1, 1, 3);
        flower.tileset_id = "mn_headwaters".into();
        let mut local = fixture::source_with_tile(4, 0, 0, 5);
        local.tileset_id = flower.tileset_id.clone();
        let mut wrong = local.clone();
        wrong.tileset_id = "mn_outdoor_headwaters_stairs".into();
        let f = fixture::frame(4, 1, vec![wrong, local.clone(), flower.clone(), local]);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let cut = crate::flower::flower_shape(&flower).unwrap();
        let mut shapes = vec![
            CellShape::Flat,
            CellShape::RaisedTop {
                height: 8.,
                solid: SolidKind::Bank,
            },
            cut,
            CellShape::Flat,
        ];
        assert_eq!(
            GroundSamples::new(&cells, &shapes).ground(5, &flower),
            Some(3)
        );
        assert_eq!(
            GroundSamples::new(&cells, &shapes).flower(5, &flower),
            Some(3)
        );
        shapes[3] = CellShape::Water;
        let samples = GroundSamples::new(&cells, &shapes);
        assert_eq!(samples.ground(5, &flower), None);
        assert_eq!(samples.flower(5, &flower), None);
        GroundSamples::flatten_unsupported(&cells, &mut shapes);
        assert_eq!(shapes[2], CellShape::Flat);
    }
    #[test]
    fn waterfall_accepts_only_matching_water_or_cave_floor() {
        let mut frame = fixture::frame(4, 1, vec![fixture::source_with_tile(1, 0, 0, 0x14); 4]);
        frame.tiles[0].source.tile_index = 0x15;
        frame.tiles[2].source.tileset_id = "dark_cave".into();
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let mut shapes = [
            CellShape::Water,
            CellShape::Flat,
            CellShape::Flat,
            CellShape::Water,
        ];
        assert_eq!(GroundSamples::new(&cells, &shapes).waterfall, Some(2));
        shapes[2] = CellShape::Waterfall;
        assert_eq!(GroundSamples::new(&cells, &shapes).waterfall, Some(3));
    }

    #[test]
    fn admission_checks_original_shapes_before_any_fallbacks() {
        let mut frame = fixture::frame(4, 1, vec![fixture::source_with_tile(1, 0, 0, 5); 4]);
        frame.tiles[0].source.tileset_id = "kanto".into();
        frame.tiles[1].source.tile_index = 6;
        let grass = |tile| CellShape::Cutout {
            ground_tile_index: tile,
            solid: SolidKind::Grass,
        };
        let mut shapes = [CellShape::Flat, grass(5), grass(6), CellShape::Water];
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        GroundSamples::flatten_unsupported(&cells, &mut shapes);
        assert_eq!(shapes[1], CellShape::Flat, "the first donor is foreign");
        assert_eq!(
            shapes[2],
            CellShape::Flat,
            "admission should be order independent"
        );
        let resolved = GroundSamples::new(&cells, &shapes);
        assert_eq!(resolved.ground(6, &cells[2].source), Some(1));
        assert_eq!(resolved.ground(5, &cells[2].source), Some(2));
    }

    #[test]
    fn dense_meadow_reuses_a_single_entry_without_retaining_the_grid() {
        const CELLS: usize = 128 * 128;
        let grass = fixture::source_with_tile(3, 0, 0, 4);
        let samples = {
            let mut frame = fixture::frame(128, 128, vec![grass.clone(); CELLS]);
            let mut shapes = vec![
                CellShape::Cutout {
                    ground_tile_index: 5,
                    solid: SolidKind::Grass,
                };
                CELLS
            ];
            // Put all the donors at the far edge, after the requesting cells.
            for tile in &mut frame.tiles[CELLS - 128..] {
                tile.source.tile_index = 5;
            }
            shapes[CELLS - 128..].fill(CellShape::Flat);
            GroundSamples::new(&frame.tiles.iter().collect::<Vec<_>>(), &shapes)
        };
        assert_eq!(samples.by_tile.len(), 1);
        for _ in 0..CELLS - 128 {
            assert_eq!(samples.ground(5, &grass), Some(CELLS - 128));
        }
    }
}
