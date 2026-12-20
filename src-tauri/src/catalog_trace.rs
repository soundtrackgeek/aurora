//! Slow-statement diagnostics for Music Library's catalog.
//!
//! In WAL mode a read statement keeps its snapshot from its first step until it is reset,
//! including the time Aurora spends handling rows in between. While Aurora holds an older
//! snapshot, Music Library cannot checkpoint the catalog before its recovery backup, so a
//! long read in Aurora can stall album removals and moves.
//!
//! SQLite's auto-extension hook runs for every connection this process opens, wherever it is
//! opened. It installs a statement profiler only on the catalog, and the profiler writes
//! statements that held their snapshot for at least [`SLOW_STATEMENT`] to aurora-timing.jsonl
//! as `catalog.slow_query` events, with the thread name and how much of the work was table
//! scanning.
use rusqlite::{
    Connection, StatementStatus,
    auto_extension::{init_auto_extension, register_auto_extension},
    ffi,
    trace::{TraceEvent, TraceEventCodes},
};
use std::{
    ffi::{c_char, c_int},
    path::Path,
    sync::OnceLock,
    time::Duration,
};

/// Statements that keep their snapshot this long are recorded (tests record every statement).
#[cfg_attr(test, allow(dead_code))]
const SLOW_STATEMENT: Duration = Duration::from_secs(2);
const MAX_SQL_CHARS: usize = 1_200;

static CATALOG_FILE_NAME: OnceLock<String> = OnceLock::new();

/// Profiles every catalog connection opened from now on. Call once at startup, after the
/// catalog location is known and before any catalog connection opens.
pub(crate) fn install(catalog_path: &Path) {
    let name = catalog_path
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_else(|| "music-library.sqlite3".to_owned());
    let _ = CATALOG_FILE_NAME.set(name);
    // SAFETY: the extension only registers a trace callback on the connection being opened;
    // it never opens or closes a database or changes the auto-extension list.
    if let Err(error) = unsafe { register_auto_extension(catalog_trace_extension) } {
        eprintln!("Aurora could not enable catalog slow-query diagnostics: {error}");
    }
}

unsafe extern "C" fn catalog_trace_extension(
    db: *mut ffi::sqlite3,
    error_message: *mut *mut c_char,
    _: *const ffi::sqlite3_api_routines,
) -> c_int {
    // SAFETY: SQLite passes the connection it is opening; the borrowed handle is not closed.
    unsafe { init_auto_extension(db, error_message, profile_if_catalog) }
}

fn profile_if_catalog(connection: Connection) -> rusqlite::Result<()> {
    if is_catalog(connection.path()) {
        connection.trace_v2(TraceEventCodes::SQLITE_TRACE_PROFILE, Some(on_trace));
    }
    Ok(())
}

fn is_catalog(path: Option<&str>) -> bool {
    let Some(expected) = CATALOG_FILE_NAME.get() else {
        return false;
    };
    path.and_then(|path| Path::new(path).file_name())
        .is_some_and(|name| name.to_string_lossy().to_lowercase() == *expected)
}

fn on_trace(event: TraceEvent<'_>) {
    let TraceEvent::Profile(statement, held) = event else {
        return;
    };
    if held < threshold() {
        return;
    }
    let thread = std::thread::current();
    let report = SlowStatement {
        thread: thread.name().unwrap_or("unnamed").to_owned(),
        held,
        full_scan_steps: statement.get_status(StatementStatus::FullscanStep),
        sort_operations: statement.get_status(StatementStatus::Sort),
        automatic_indexes: statement.get_status(StatementStatus::AutoIndex),
        vm_steps: statement.get_status(StatementStatus::VmStep),
        sql: statement.sql().into_owned(),
    };
    #[cfg(test)]
    tests::capture(&report);
    crate::timing::record("catalog.slow_query", &report.context(), held);
}

#[cfg(not(test))]
fn threshold() -> Duration {
    SLOW_STATEMENT
}

#[cfg(test)]
fn threshold() -> Duration {
    Duration::ZERO
}

struct SlowStatement {
    thread: String,
    held: Duration,
    full_scan_steps: i32,
    sort_operations: i32,
    automatic_indexes: i32,
    vm_steps: i32,
    sql: String,
}

impl SlowStatement {
    /// One line: who held the snapshot, for how long, how it was spent, and the statement.
    fn context(&self) -> String {
        let collapsed = self.sql.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut sql: String = collapsed.chars().take(MAX_SQL_CHARS).collect();
        if collapsed.chars().count() > MAX_SQL_CHARS {
            sql.push('…');
        }
        format!(
            "thread={} held_ms={} full_scan_steps={} sorts={} auto_indexes={} vm_steps={} sql={sql}",
            self.thread,
            self.held.as_millis(),
            self.full_scan_steps,
            self.sort_operations,
            self.automatic_indexes,
            self.vm_steps,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static CAPTURED: Mutex<Vec<String>> = Mutex::new(Vec::new());

    pub(super) fn capture(report: &SlowStatement) {
        CAPTURED.lock().unwrap().push(report.context());
    }

    fn captured_with(marker: &str) -> Vec<String> {
        CAPTURED
            .lock()
            .unwrap()
            .iter()
            .filter(|line| line.contains(marker))
            .cloned()
            .collect()
    }

    #[test]
    fn profiles_statements_on_catalog_connections_only() {
        // A native path on every platform: a Windows-style string has no file name on macOS.
        install(&std::env::temp_dir().join("music-library.sqlite3"));
        let directory = tempfile::tempdir().unwrap();

        let catalog = Connection::open(directory.path().join("Music-Library.sqlite3")).unwrap();
        catalog
            .execute_batch("CREATE TABLE tracks (id INTEGER PRIMARY KEY, title TEXT);")
            .unwrap();
        catalog
            .execute_batch(
                "INSERT INTO tracks (title)
                 WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 500)
                 SELECT 'song ' || i FROM n;",
            )
            .unwrap();
        let count: i64 = catalog
            .query_row(
                "SELECT COUNT(*) /* catalog-marker */ FROM tracks WHERE title LIKE '%9%'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(count > 0);

        let other = Connection::open(directory.path().join("aurora-state.sqlite3")).unwrap();
        other
            .query_row("SELECT 1 /* other-marker */", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap();

        let lines = captured_with("catalog-marker");
        assert_eq!(lines.len(), 1, "{lines:?}");
        let line = &lines[0];
        assert!(line.starts_with("thread="), "{line}");
        // A LIKE with a leading wildcard reads every row.
        let full_scan_steps: i64 = line
            .split_whitespace()
            .find_map(|field| field.strip_prefix("full_scan_steps="))
            .unwrap()
            .parse()
            .unwrap();
        assert!(full_scan_steps >= 499, "{line}");
        assert!(
            line.contains("sql=SELECT COUNT(*) /* catalog-marker */ FROM tracks"),
            "{line}"
        );
        assert!(captured_with("other-marker").is_empty());
    }

    #[test]
    fn context_collapses_whitespace_and_truncates_long_statements() {
        let report = SlowStatement {
            thread: "aurora-catalog".into(),
            held: Duration::from_millis(61_250),
            full_scan_steps: 1_130_000,
            sort_operations: 1,
            automatic_indexes: 0,
            vm_steps: 9_000_000,
            sql: format!(
                "SELECT *\n    FROM tracks\n    WHERE {}",
                "x = 1 OR ".repeat(400)
            ),
        };
        let context = report.context();
        assert!(context.starts_with(
            "thread=aurora-catalog held_ms=61250 full_scan_steps=1130000 sorts=1 auto_indexes=0 vm_steps=9000000 sql=SELECT * FROM tracks WHERE x = 1"
        ));
        assert!(context.ends_with('…'));
        assert!(context.chars().count() < MAX_SQL_CHARS + 200);
    }
}
