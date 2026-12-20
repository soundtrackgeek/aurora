//! Best-effort local diagnostics. Playback callers never perform log file I/O or wait
//! for the writer; a full queue drops events and reports the count on the next record.
use serde::Serialize;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, SyncSender},
    },
    time::{Duration, Instant},
};

const MAX_BYTES: u64 = 5 * 1024 * 1024;
static SENDER: OnceLock<SyncSender<Event>> = OnceLock::new();
static SEQUENCE: AtomicU64 = AtomicU64::new(1);
static DROPPED: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize)]
struct Event {
    timestamp_ms: i64,
    process_id: u32,
    thread_id: String,
    version: &'static str,
    span_id: u64,
    operation: &'static str,
    context: String,
    stage: &'static str,
    event: &'static str,
    elapsed_ms: u64,
    stage_ms: u64,
    dropped_events: u64,
}

pub(crate) fn initialize(directory: &Path) {
    let path = directory.join("aurora-timing.jsonl");
    let (sender, receiver) = mpsc::sync_channel(2048);
    if SENDER.get().is_some() {
        return;
    }
    if std::thread::Builder::new()
        .name("aurora-timing-writer".into())
        .spawn(move || {
            for event in receiver {
                if write_event(&path, &event, MAX_BYTES).is_err() {
                    DROPPED.fetch_add(1 + event.dropped_events, Ordering::Relaxed);
                }
            }
        })
        .is_ok()
    {
        let _ = SENDER.set(sender);
        Span::new("diagnostics.startup", "").finish(true);
    }
}

fn previous_path(path: &Path) -> PathBuf {
    path.with_extension("previous.jsonl")
}

fn write_event(path: &Path, event: &Event, max_bytes: u64) -> std::io::Result<()> {
    let mut bytes = serde_json::to_vec(event)?;
    bytes.push(b'\n');
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::metadata(path).is_ok_and(|metadata| metadata.len() + bytes.len() as u64 > max_bytes) {
        let previous = previous_path(path);
        match fs::remove_file(&previous) {
            Ok(()) => (),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => return Err(error),
        }
        fs::rename(path, previous)?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(&bytes)
}

fn enqueue(sender: &SyncSender<Event>, mut event: Event, dropped: &AtomicU64) {
    event.dropped_events = dropped.swap(0, Ordering::Relaxed);
    if let Err(error) = sender.try_send(event) {
        let (mpsc::TrySendError::Full(event) | mpsc::TrySendError::Disconnected(event)) = error;
        dropped.fetch_add(1 + event.dropped_events, Ordering::Relaxed);
    }
}

/// Records one completed observation that has no span of its own, such as a statement that
/// held a database snapshot too long. `context` may be longer than a span's (up to 2,000
/// characters) so a whole statement fits.
pub(crate) fn record(operation: &'static str, context: &str, elapsed: Duration) {
    if let Some(sender) = SENDER.get() {
        enqueue(sender, observation(operation, context, elapsed), &DROPPED);
    }
}

fn observation(operation: &'static str, context: &str, elapsed: Duration) -> Event {
    let thread = std::thread::current();
    let elapsed_ms = elapsed.as_millis() as u64;
    Event {
        timestamp_ms: crate::state_sync::now_ms(),
        process_id: std::process::id(),
        thread_id: match thread.name() {
            Some(name) => format!("{name} {:?}", thread.id()),
            None => format!("{:?}", thread.id()),
        },
        version: env!("CARGO_PKG_VERSION"),
        span_id: SEQUENCE.fetch_add(1, Ordering::Relaxed),
        operation,
        context: context.chars().take(2_000).collect(),
        stage: "observed",
        event: "slow",
        elapsed_ms,
        stage_ms: elapsed_ms,
        dropped_events: 0,
    }
}

pub(crate) struct Span {
    sender: Option<SyncSender<Event>>,
    id: u64,
    operation: &'static str,
    context: String,
    start: Instant,
    stage_start: Instant,
    stage: &'static str,
    outcome: &'static str,
    /// For frequent operations: events wait here and are written only when the
    /// span ends slow or unsuccessful.
    held: Option<(Duration, Vec<Event>)>,
}

impl Span {
    pub(crate) fn new(operation: &'static str, context: &str) -> Self {
        Self::with_sender(operation, context, SENDER.get().cloned())
    }

    /// Like `new`, but for operations that run several times a second: the trace
    /// is written only if the span takes at least `threshold` or does not succeed.
    pub(crate) fn when_slow(operation: &'static str, context: &str, threshold: Duration) -> Self {
        Self::held_with_sender(operation, context, SENDER.get().cloned(), threshold)
    }

    fn held_with_sender(
        operation: &'static str,
        context: &str,
        sender: Option<SyncSender<Event>>,
        threshold: Duration,
    ) -> Self {
        let now = Instant::now();
        let mut span = Self {
            held: sender.as_ref().map(|_| (threshold, Vec::new())),
            sender,
            id: SEQUENCE.fetch_add(1, Ordering::Relaxed),
            operation,
            context: context.chars().take(512).collect(),
            start: now,
            stage_start: now,
            stage: "start",
            outcome: "returned_without_success",
        };
        span.emit("begin");
        span
    }

    fn with_sender(
        operation: &'static str,
        context: &str,
        sender: Option<SyncSender<Event>>,
    ) -> Self {
        let now = Instant::now();
        let mut span = Self {
            sender,
            id: SEQUENCE.fetch_add(1, Ordering::Relaxed),
            operation,
            context: context.chars().take(512).collect(),
            start: now,
            stage_start: now,
            stage: "start",
            outcome: "returned_without_success",
            held: None,
        };
        span.emit("begin");
        span
    }

    pub(crate) fn stage(&mut self, stage: &'static str) {
        self.emit("stage_end");
        self.stage = stage;
        self.stage_start = Instant::now();
        self.emit("stage_begin");
    }

    pub(crate) fn finish(&mut self, success: bool) {
        self.outcome = if success { "success" } else { "error" };
    }

    /// Records a point-in-time observation (a progress message, an I/O sample)
    /// inside the current stage without ending it.
    pub(crate) fn note(&mut self, detail: &str) {
        self.emit_with("note", detail.chars().take(512).collect());
    }

    fn emit(&mut self, event: &'static str) {
        self.emit_with(event, self.context.clone());
    }

    fn emit_with(&mut self, event: &'static str, context: String) {
        if let Some(sender) = &self.sender {
            let event = Event {
                timestamp_ms: crate::state_sync::now_ms(),
                process_id: std::process::id(),
                thread_id: format!("{:?}", std::thread::current().id()),
                version: env!("CARGO_PKG_VERSION"),
                span_id: self.id,
                operation: self.operation,
                context,
                stage: self.stage,
                event,
                elapsed_ms: self.start.elapsed().as_millis() as u64,
                stage_ms: self.stage_start.elapsed().as_millis() as u64,
                dropped_events: 0,
            };
            match &mut self.held {
                Some((_, events)) => events.push(event),
                None => enqueue(sender, event, &DROPPED),
            }
        }
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        let outcome = if std::thread::panicking() {
            "panic"
        } else {
            self.outcome
        };
        self.emit(outcome);
        if let (Some(sender), Some((threshold, events))) = (&self.sender, self.held.take())
            && (outcome != "success" || self.start.elapsed() >= threshold)
        {
            for event in events {
                enqueue(sender, event, &DROPPED);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(context: &str) -> Event {
        Event {
            timestamp_ms: 1,
            process_id: 1,
            thread_id: "test".into(),
            version: "test",
            span_id: 1,
            operation: "test",
            context: context.into(),
            stage: "copy",
            event: "begin",
            elapsed_ms: 0,
            stage_ms: 0,
            dropped_events: 0,
        }
    }

    #[test]
    fn held_spans_write_only_slow_or_unsuccessful_traces() {
        let threshold = Duration::from_millis(50);
        let (sender, receiver) = mpsc::sync_channel(64);
        {
            let mut fast =
                Span::held_with_sender("playback.snapshot", "", Some(sender.clone()), threshold);
            fast.stage("build_snapshot");
            fast.finish(true);
        }
        assert!(receiver.try_recv().is_err());

        let slow_id;
        {
            let mut slow =
                Span::held_with_sender("playback.snapshot", "", Some(sender.clone()), threshold);
            slow_id = slow.id;
            slow.stage("persist_state");
            slow.start -= Duration::from_secs(1);
            slow.finish(true);
        }
        let failed_id;
        {
            let mut failed =
                Span::held_with_sender("playback.snapshot", "", Some(sender), threshold);
            failed_id = failed.id;
            failed.stage("synchronize_audio_runtime");
        }
        let events = receiver.iter().collect::<Vec<_>>();
        assert_eq!(events.first().map(|event| event.event), Some("begin"));
        assert!(
            events
                .iter()
                .any(|event| event.span_id == slow_id && event.event == "success")
        );
        assert!(events.iter().any(|event| {
            event.span_id == failed_id && event.event == "returned_without_success"
        }));
        assert_eq!(events.len(), 8);
    }

    #[test]
    fn slow_stage_and_early_return_are_correlated_in_written_trace() {
        let (sender, receiver) = mpsc::sync_channel(16);
        let span_id;
        {
            let mut span = Span::with_sender("shortcut.playback", "next", Some(sender));
            span_id = span.id;
            span.stage("playback_lock_wait");
            // Simulate a long wait without slowing down the test suite.
            span.start -= std::time::Duration::from_secs(20);
            span.stage_start -= std::time::Duration::from_secs(20);
            span.stage("playback_lock_held");
            // An early ? return must leave the unfinished stage and outcome visible.
        }
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("trace.jsonl");
        for event in receiver {
            write_event(&path, &event, MAX_BYTES).unwrap();
        }
        let records: Vec<serde_json::Value> = fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert!(records.iter().all(|record| record["span_id"] == span_id));
        let wait = records
            .iter()
            .find(|record| {
                record["stage"] == "playback_lock_wait" && record["event"] == "stage_end"
            })
            .unwrap();
        assert!(wait["stage_ms"].as_u64().unwrap() >= 20_000);
        let last = records.last().unwrap();
        assert_eq!(last["stage"], "playback_lock_held");
        assert_eq!(last["event"], "returned_without_success");
    }

    #[test]
    fn observations_carry_duration_thread_name_and_long_context() {
        let long = "x".repeat(3_000);
        let event = std::thread::Builder::new()
            .name("aurora-catalog".into())
            .spawn(move || observation("catalog.slow_query", &long, Duration::from_millis(61_250)))
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(event.operation, "catalog.slow_query");
        assert_eq!(event.event, "slow");
        assert_eq!((event.elapsed_ms, event.stage_ms), (61_250, 61_250));
        assert!(event.thread_id.starts_with("aurora-catalog ThreadId("));
        assert_eq!(event.context.len(), 2_000);
    }

    #[test]
    fn notes_record_observations_inside_the_current_stage() {
        let (sender, receiver) = mpsc::sync_channel(16);
        {
            let mut span = Span::with_sender("bridge.process", "applyBatch plan", Some(sender));
            span.stage("cataloging");
            span.note("searchIndex: Rebuilding the search index");
            span.finish(true);
        }
        let events: Vec<Event> = receiver.try_iter().collect();
        let note = events.iter().find(|event| event.event == "note").unwrap();
        assert_eq!(note.stage, "cataloging");
        assert_eq!(note.context, "searchIndex: Rebuilding the search index");
        assert_eq!(events.last().unwrap().context, "applyBatch plan");
    }

    #[test]
    fn full_queue_drops_without_waiting_and_reports_loss() {
        let (sender, receiver) = mpsc::sync_channel(1);
        let dropped = AtomicU64::new(0);
        enqueue(&sender, event("first"), &dropped);
        enqueue(&sender, event("second"), &dropped);
        enqueue(&sender, event("third"), &dropped);
        assert_eq!(receiver.try_recv().unwrap().dropped_events, 0);
        enqueue(&sender, event("fourth"), &dropped);
        assert_eq!(receiver.try_recv().unwrap().dropped_events, 2);
    }

    #[test]
    fn rotation_keeps_latest_two_files_and_json_escapes_context() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("timing.jsonl");
        for context in ["first", "second", "title\n\"quoted\""] {
            write_event(&path, &event(context), 1).unwrap();
        }
        let previous: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(previous_path(&path)).unwrap()).unwrap();
        assert_eq!(previous["context"], "second");
        let current = fs::read_to_string(path).unwrap();
        assert_eq!(current.lines().count(), 1);
        let value: serde_json::Value = serde_json::from_str(&current).unwrap();
        assert_eq!(value["context"], "title\n\"quoted\"");
    }
}
