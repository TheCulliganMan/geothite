//! Bounded context around slow intervals. Full rows remain addressable by ID.
use std::collections::VecDeque;

use serde_json::{Value, json};

use super::{Frame, MAIN, RENDER, longest, ms};

const LEAD: usize = 6;
const TAIL: usize = 6;
const LIMIT: usize = 60;

#[derive(Default)]
pub(super) struct Captures {
    history: VecDeque<Value>,
    active: Option<Capture>,
}

struct Capture {
    frames: Vec<Value>,
    first_stall: u32,
    worst: (f64, u32),
    stalls: usize,
    tail: usize,
    start_ms: f64,
    end_ms: f64,
}

impl Captures {
    pub(super) fn observe(&mut self, frame: &Frame, threshold: f64) -> Option<Value> {
        let update = &frame.update;
        let gap = frame.interval_ms.unwrap_or_default();
        let slow = gap >= threshold;
        let sample = json!({
            "id":update.id, "scene":update.scene, "map":update.map.as_ref(),
            "elapsed_ms":frame.elapsed_ms, "interval_ms":frame.interval_ms,
            "main_ms":ms(update.phases[0]), "render_ms":ms(frame.phases[0]),
            "main":longest(MAIN, &update.phases), "render":longest(RENDER, &frame.phases),
            "jobs":frame.jobs().map(|(name, _)| name).collect::<Vec<_>>(),
            "pipelines":frame.pipelines_waiting, "upload_bytes":update.uploads.bytes,
            "battle_waits":update.battle_waits, "dropped_frames":frame.dropped,
        });
        if slow && self.active.is_none() {
            let start_ms = self.history.front().map_or(frame.elapsed_ms - gap, |row| {
                row["elapsed_ms"].as_f64().unwrap_or_default()
                    - row["interval_ms"].as_f64().unwrap_or_default()
            });
            self.active = Some(Capture {
                frames: self.history.drain(..).collect(),
                first_stall: update.id,
                worst: (gap, update.id),
                stalls: 0,
                tail: TAIL,
                start_ms,
                end_ms: frame.elapsed_ms,
            });
        }
        if let Some(capture) = &mut self.active {
            capture.frames.push(sample.clone());
            capture.end_ms = frame.elapsed_ms;
            if slow {
                capture.stalls += 1;
                capture.tail = TAIL;
                if gap > capture.worst.0 {
                    capture.worst = (gap, update.id);
                }
            } else {
                capture.tail -= 1;
            }
        }
        if self.history.len() == LEAD {
            self.history.pop_front();
        }
        self.history.push_back(sample);
        if self.active.as_ref().is_some_and(|c| c.tail == 0 || c.frames.len() >= LIMIT) {
            self.close()
        } else {
            None
        }
    }

    pub(super) fn close(&mut self) -> Option<Value> {
        let capture = self.active.take()?;
        Some(json!({
            "type":"hitch", "first_stall":capture.first_stall, "stalls":capture.stalls,
            "worst_frame":capture.worst.1, "max_ms":capture.worst.0,
            "start_ms":capture.start_ms, "end_ms":capture.end_ms,
            "partial_tail":capture.tail != 0, "frames":capture.frames,
        }))
    }
}
