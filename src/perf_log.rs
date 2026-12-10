//! Opt-in timing instrumentation for the live scroll/click lag investigation
//! (coord-tui, queue panel). Active only when `COORD_TUI_PERF_LOG` is set to
//! a file path; every call is then a no-op aside from one `OnceLock` read
//! when the env var is unset, so this carries no cost for a normal run.
//!
//! Throwaway instrumentation — delete before this branch merges anywhere.

use std::fs::OpenOptions;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

static PERF_LOG: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();

fn log_file() -> Option<&'static Mutex<std::fs::File>> {
    PERF_LOG
        .get_or_init(|| {
            let path = std::env::var("COORD_TUI_PERF_LOG").ok()?;
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .ok()
                .map(Mutex::new)
        })
        .as_ref()
}

/// Append one line: `elapsed_us\tlabel\textra`. No-op when
/// `COORD_TUI_PERF_LOG` is unset.
pub(crate) fn log_line(label: &str, elapsed: std::time::Duration, extra: &str) {
    if let Some(f) = log_file() {
        if let Ok(mut f) = f.lock() {
            let _ = writeln!(f, "{}\t{}\t{}", elapsed.as_micros(), label, extra);
        }
    }
}
