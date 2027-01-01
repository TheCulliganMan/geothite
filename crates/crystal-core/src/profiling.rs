//! Optional host timing for synchronous gameplay work. No game state or
//! injected clock is consulted. A host without a sink does no clock reads.

use std::sync::OnceLock;
use std::time::Instant;

type Sink = fn(&'static str, Instant, Instant);
static SINK: OnceLock<Sink> = OnceLock::new();

/// Select the process-wide native interval sink. Subsequent calls are ignored.
#[cfg(not(target_arch = "wasm32"))]
pub fn install(sink: fn(&'static str, Instant, Instant)) {
    let _ = SINK.set(sink);
}

/// A synchronous group of consecutive intervals on the calling thread.
#[must_use]
pub struct Phase(Option<(Sink, &'static str, Instant)>);

impl Phase {
    /// Start an interval, ending it at the next phase or at scope exit.
    #[inline]
    pub fn start(name: &'static str) -> Self {
        Self(SINK.get().map(|&sink| (sink, name, Instant::now())))
    }

    /// Emit the preceding interval and begin the next at the same boundary.
    #[inline]
    pub fn next(&mut self, name: &'static str) {
        if let Some((sink, previous, start)) = self.0 {
            let end = Instant::now();
            self.0 = Some((sink, name, end));
            sink(previous, start, end);
        }
    }
}

impl Drop for Phase {
    #[inline]
    fn drop(&mut self) {
        if let Some((sink, name, start)) = self.0 {
            sink(name, start, Instant::now());
        }
    }
}
