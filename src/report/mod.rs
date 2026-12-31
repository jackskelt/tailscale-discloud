//! Recent logs kept in memory for problem reports.

use std::collections::VecDeque;
use std::fmt::{Debug, Write};
use std::sync::{Mutex, PoisonError};

use tracing::field::{Field, Visit};
use tracing::{Event, Subscriber};
use tracing_subscriber::fmt::{format::Writer, time::FormatTime, time::SystemTime};
use tracing_subscriber::layer::{Context, Layer};

pub mod redact;

const MAX_LINES: usize = 200;
const MAX_LINE_BYTES: usize = 1000;

/// Fields that hold user data, which are never stored.
const PRIVATE_FIELDS: [&str; 13] = [
    "address",
    "backup",
    "client_addr",
    "host",
    "hostname",
    "identity",
    "name",
    "tag",
    "target",
    "target_addr",
    "target_host",
    "token",
    "value",
];

/// A tracing layer keeping the last lines logged through it. Span fields are left out because they carry request payloads.
pub struct LogBuffer(Mutex<VecDeque<String>>);

pub static APP_LOGS: LogBuffer = LogBuffer::new();
pub static TAILSCALED_LOGS: LogBuffer = LogBuffer::new();

impl LogBuffer {
    const fn new() -> Self {
        Self(Mutex::new(VecDeque::new()))
    }

    /// The stored lines, oldest first and not yet redacted.
    pub fn lines(&self) -> Vec<String> {
        let lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        lines.iter().cloned().collect()
    }
}

impl<S: Subscriber> Layer<S> for &'static LogBuffer {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let mut line = String::new();
        let _ = SystemTime.format_time(&mut Writer::new(&mut line));
        let _ = write!(line, " {}", event.metadata().level());
        event.record(&mut LineVisitor(&mut line));

        // Cut between words, since half of a secret might not be recognized by the redaction
        if line.len() > MAX_LINE_BYTES {
            let end = line.floor_char_boundary(MAX_LINE_BYTES);
            line.truncate(line[..end].rfind(char::is_whitespace).unwrap_or(0));
            line.push_str(" …");
        }

        let mut lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if lines.len() == MAX_LINES {
            lines.pop_front();
        }
        lines.push_back(line);
    }
}

struct LineVisitor<'a>(&'a mut String);

impl Visit for LineVisitor<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.record_debug(field, &format_args!("{value}"));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        let _ = match field.name() {
            "message" => write!(self.0, " {value:?}"),
            name if PRIVATE_FIELDS.contains(&name) => write!(self.0, " {name}=<redacted>"),
            name => write!(self.0, " {name}={value:?}"),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing_subscriber::prelude::*;

    static BUFFER: LogBuffer = LogBuffer::new();

    #[test]
    fn keeps_a_bounded_history_without_private_fields() {
        let subscriber = tracing_subscriber::registry().with(&BUFFER);
        tracing::subscriber::with_default(subscriber, || {
            for i in 0..MAX_LINES + 5 {
                tracing::info!("line {i}");
            }
            let _span = tracing::info_span!("request", payload = "secret-span").entered();
            tracing::warn!(name = %"secret-name", local_port = 80, error = "boom", "failed");
            tracing::info!("{}", "word ".repeat(MAX_LINE_BYTES));
        });

        let lines = BUFFER.lines();
        assert_eq!(lines.len(), MAX_LINES);
        assert!(lines[0].ends_with("INFO line 7"), "{}", lines[0]);
        assert!(
            lines[MAX_LINES - 2].ends_with("WARN failed name=<redacted> local_port=80 error=boom")
        );
        assert!(lines[MAX_LINES - 1].len() <= MAX_LINE_BYTES + " …".len());
        assert!(lines[MAX_LINES - 1].ends_with("word …"));
    }
}
