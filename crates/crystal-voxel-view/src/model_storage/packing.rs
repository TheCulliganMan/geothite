//! Reversible layout for native GLBs. JSON, padding, image data and the
//! lengths of all buffers stay intact. Both sides derive the same ranges
//! from the unchanged JSON chunk, with no side table in the executable.

pub(crate) const FORMAT: &str = "geothite-model-gzip-file-v2";

struct Region {
    start: usize,
    end: usize,
    stride: usize,
    indices: bool,
}

fn regions(data: &[u8]) -> Option<Vec<Region>> {
    if data.get(..4)? != b"glTF" || data.get(16..20)? != b"JSON" {
        return None;
    }
    let length = u32::from_le_bytes(data.get(12..16)?.try_into().ok()?) as usize;
    let end = 20usize.checked_add(length)?;
    let json: serde_json::Value = serde_json::from_slice(data.get(20..end)?).ok()?;
    let bin = end.checked_add(8)?;
    if data.get(end + 4..bin)? != b"BIN\0" {
        return None;
    }
    let views = json.get("bufferViews")?.as_array()?;
    let mut ranges = Vec::new();
    for accessor in json.get("accessors")?.as_array()? {
        let Some(id) = accessor.get("bufferView") else {
            continue;
        };
        let view = views.get(usize::try_from(id.as_u64()?).ok()?)?;
        if view.get("buffer")?.as_u64()? != 0 || view.get("byteStride").is_some() {
            continue;
        }
        let width = match accessor.get("componentType")?.as_u64()? {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            _ => continue,
        };
        let lanes = match accessor.get("type")?.as_str()? {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            _ => continue,
        };
        let stride = lanes * width;
        let offset = usize::try_from(view.get("byteOffset").map_or(Some(0), |v| v.as_u64())?).ok()?;
        let start = bin.checked_add(offset)?;
        let size = usize::try_from(view.get("byteLength")?.as_u64()?).ok()?;
        let end = start.checked_add(size)?;
        if end > data.len() || size < 256 || stride == 1 || size % stride != 0 {
            continue;
        }
        let indices = lanes == 1 && view.get("target").and_then(|v| v.as_u64()) == Some(34963);
        ranges.push(Region { start, end, stride, indices });
    }
    ranges.sort_by_key(|v| (v.start, v.end, v.stride));
    Some(ranges)
}

// Triangle lists tend to refer to nearby vertices. Modular differences
// retain even the wraparound bits of 16- and 32-bit indices exactly.
fn delta(data: &mut [u8], width: usize, inverse: bool) {
    let mut last = 0u32;
    for item in data.chunks_exact_mut(width) {
        let mut word = [0; 4];
        word[..width].copy_from_slice(item);
        let value = u32::from_le_bytes(word);
        let next = if inverse { last.wrapping_add(value) } else { value.wrapping_sub(last) };
        last = if inverse { next } else { value };
        item.copy_from_slice(&next.to_le_bytes()[..width]);
    }
}

/// Separate byte lanes of a vertex so gzip can exploit repeated components
/// and exponents. Return false if no supported regions were found.
pub(crate) fn reorder(data: &mut [u8], inverse: bool) -> bool {
    let Some(ranges) = regions(data) else {
        return false;
    };
    let mut previous = 0;
    let mut scratch = Vec::new();
    for region in ranges {
        if region.start < previous {
            continue;
        }
        previous = region.end;
        let bytes = &mut data[region.start..region.end];
        let count = bytes.len() / region.stride;
        if region.indices && !inverse {
            delta(bytes, region.stride, false);
        }
        scratch.resize(bytes.len(), 0u8);
        for lane in 0..region.stride {
            let plane = lane * count;
            for i in 0..count {
                let interleaved = i * region.stride + lane;
                if inverse {
                    scratch[interleaved] = bytes[plane + i];
                } else {
                    scratch[plane + i] = bytes[interleaved];
                }
            }
        }
        bytes.copy_from_slice(&scratch);
        if region.indices && inverse {
            delta(bytes, region.stride, true);
        }
    }
    previous != 0
}
