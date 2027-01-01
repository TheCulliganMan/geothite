//! Feed Bevy's existing detailed system spans into the same timeline.
use std::cell::RefCell;
use std::fmt::Debug;
use std::sync::{Arc, OnceLock};

use bevy::app::App;
use bevy::log::BoxedLayer;
use bevy::log::tracing::field::{Field, Visit};
use bevy::log::tracing::span::{Attributes, Id};
use bevy::log::tracing_subscriber::layer::{Context, Layer};
use bevy::log::tracing_subscriber::registry::{LookupSpan, Registry};
use bevy::platform::time::Instant;

use super::{Record, enabled, send};

/// Attach to the native operation-trace subscriber when a frame file is requested.
pub fn layer(_: &mut App) -> Option<BoxedLayer> {
    std::env::var_os("GEOTHITE_FRAME_PROFILE").filter(|path| !path.is_empty())?;
    Some(Box::new(SystemLayer))
}

struct SystemLayer;

#[derive(Default)]
struct Name(Option<Arc<str>>);

impl Visit for Name {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "name" {
            self.0 = Some(Arc::from(format!("{value:?}").trim_matches('"')));
        }
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "name" {
            self.0 = Some(Arc::from(value));
        }
    }
}

struct Running {
    id: Id,
    name: Arc<str>,
    commands: bool,
    start: Instant,
}

thread_local! {
    static STACK: RefCell<Vec<Running>> = const { RefCell::new(Vec::new()) };
}

impl Layer<Registry> for SystemLayer {
    fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: Context<'_, Registry>) {
        if matches!(attrs.metadata().name(), "system" | "system_commands")
            && let Some(span) = ctx.span(id)
        {
            let mut name = Name::default();
            attrs.record(&mut name);
            span.extensions_mut().insert(name);
        }
    }

    fn on_enter(&self, id: &Id, ctx: Context<'_, Registry>) {
        if !enabled() {
            return;
        }
        let Some(span) = ctx.span(id) else { return };
        let commands = match span.name() {
            "system" => false,
            "system_commands" => true,
            _ => return,
        };
        let Some(name) = span.extensions().get::<Name>().and_then(|v| v.0.clone()) else {
            return;
        };
        STACK.with_borrow_mut(|stack| stack.push(Running {
            id: id.clone(), name, commands, start: Instant::now(),
        }));
    }

    fn on_exit(&self, id: &Id, _: Context<'_, Registry>) {
        let running = STACK.with_borrow_mut(|stack| {
            if stack.last().is_some_and(|top| top.id == *id) { stack.pop() } else { None }
        });
        let Some(running) = running else { return };
        let end = Instant::now();
        super::waterfall::system(&running.name, running.commands, running.start, end);
        let duration_ms = (end - running.start).as_secs_f64() * 1000.;
        static LIMIT: OnceLock<f64> = OnceLock::new();
        let limit = LIMIT.get_or_init(|| {
            std::env::var("GEOTHITE_SYSTEM_MS").ok()
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite() && *v >= 0.)
                .unwrap_or(0.25)
        });
        if duration_ms >= *limit {
            send(Record::System {
                name: running.name,
                start: running.start,
                duration_ms,
                commands: running.commands,
            });
        }
    }
}
