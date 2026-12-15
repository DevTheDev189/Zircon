//! Crash detection, Tier 1 self-healing, and exponential-backoff circuit breaker.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tracing::{info, warn};

pub const CRASH_WINDOW_SECS: u64 = 600;
pub const MAX_CRASHES_IN_WINDOW: usize = 3;
pub const FAST_BOOT_THRESHOLD_SECS: u64 = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchdogAction {
    RestartImmediate { delay: Duration },
    TripCircuitBreaker { reason: String, crash_file: Option<PathBuf> },
}

#[derive(Debug)]
pub struct WatchdogCircuitBreaker {
    crash_history: VecDeque<Instant>,
    instance_dir: PathBuf,
}

impl WatchdogCircuitBreaker {
    pub fn new(instance_dir: PathBuf) -> Self {
        Self {
            crash_history: VecDeque::new(),
            instance_dir,
        }
    }

    /// Records an abnormal process exit and decides whether to attempt Tier 1
    /// self-healing + restart or trip the circuit breaker.
    pub fn record_crash(&mut self, runtime: Duration) -> WatchdogAction {
        let now = Instant::now();
        self.crash_history.push_back(now);

        while let Some(&first) = self.crash_history.front() {
            if now.duration_since(first).as_secs() > CRASH_WINDOW_SECS {
                self.crash_history.pop_front();
            } else {
                break;
            }
        }

        if self.detect_oom() {
            return WatchdogAction::TripCircuitBreaker {
                reason: "Server ran out of JVM heap memory (OutOfMemoryError)".to_string(),
                crash_file: self.find_latest_crash_report(),
            };
        }

        let is_fast_boot = runtime.as_secs() < FAST_BOOT_THRESHOLD_SECS;
        if self.crash_history.len() >= MAX_CRASHES_IN_WINDOW && is_fast_boot {
            WatchdogAction::TripCircuitBreaker {
                reason: format!(
                    "Boot loop detected: server crashed {} times in {} minutes",
                    self.crash_history.len(),
                    CRASH_WINDOW_SECS / 60
                ),
                crash_file: self.find_latest_crash_report(),
            }
        } else {
            let delay = match self.crash_history.len() {
                1 => Duration::from_secs(3),
                2 => Duration::from_secs(15),
                _ => Duration::from_secs(45),
            };
            self.clean_stale_locks();
            WatchdogAction::RestartImmediate { delay }
        }
    }

    pub fn reset_window(&mut self) {
        self.crash_history.clear();
    }

    pub fn crash_count_in_window(&self) -> usize {
        self.crash_history.len()
    }

    pub fn clean_stale_locks(&self) {
        let lock_path = self.instance_dir.join("world").join("session.lock");
        if lock_path.is_file() {
            if let Err(e) = std::fs::remove_file(&lock_path) {
                warn!("Failed to clear orphaned session.lock: {e}");
            } else {
                info!("Watchdog successfully pruned stale world/session.lock");
            }
        }
    }

    pub fn detect_oom(&self) -> bool {
        let log_file = self.instance_dir.join("logs").join("latest.log");
        if !log_file.is_file() {
            return false;
        }
        if let Ok(content) = std::fs::read_to_string(log_file) {
            let tail = if content.len() > 10_000 {
                &content[content.len() - 10_000..]
            } else {
                &content
            };
            return tail.contains("java.lang.OutOfMemoryError");
        }
        false
    }

    pub fn find_latest_crash_report(&self) -> Option<PathBuf> {
        let crash_dir = self.instance_dir.join("crash-reports");
        let Ok(entries) = std::fs::read_dir(&crash_dir) else {
            return None;
        };
        entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("txt"))
            .max_by_key(|p| {
                p.metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exponential_backoff_and_circuit_trip_after_three_fast_crashes() {
        let dir = crate::test_util::temp_dir("watchdog_trip");
        let world_dir = dir.join("world");
        std::fs::create_dir_all(&world_dir).unwrap();
        std::fs::write(world_dir.join("session.lock"), b"locked").unwrap();

        let mut wb = WatchdogCircuitBreaker::new(dir.clone());

        // Attempt 1 -> 3s backoff + cleans stale session.lock
        let a1 = wb.record_crash(Duration::from_secs(5));
        assert_eq!(a1, WatchdogAction::RestartImmediate { delay: Duration::from_secs(3) });
        assert!(!world_dir.join("session.lock").exists());

        // Attempt 2 -> 15s backoff
        let a2 = wb.record_crash(Duration::from_secs(12));
        assert_eq!(a2, WatchdogAction::RestartImmediate { delay: Duration::from_secs(15) });

        // Attempt 3 (< 60s) -> trips circuit breaker
        let a3 = wb.record_crash(Duration::from_secs(8));
        assert!(matches!(a3, WatchdogAction::TripCircuitBreaker { .. }));

        // Resetting window clears history
        wb.reset_window();
        assert_eq!(wb.crash_count_in_window(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn oom_trips_circuit_breaker_immediately() {
        let dir = crate::test_util::temp_dir("watchdog_oom");
        let logs_dir = dir.join("logs");
        std::fs::create_dir_all(&logs_dir).unwrap();
        std::fs::write(
            logs_dir.join("latest.log"),
            "[Server thread/ERROR]: java.lang.OutOfMemoryError: Java heap space\n",
        )
        .unwrap();

        let mut wb = WatchdogCircuitBreaker::new(dir.clone());
        let action = wb.record_crash(Duration::from_secs(120));
        match action {
            WatchdogAction::TripCircuitBreaker { reason, .. } => {
                assert!(reason.contains("OutOfMemoryError"));
            }
            other => panic!("expected TripCircuitBreaker on OOM, got {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn runtime_crashes_above_fast_boot_threshold_use_45s_backoff() {
        let dir = crate::test_util::temp_dir("watchdog_runtime");
        let mut wb = WatchdogCircuitBreaker::new(dir.clone());
        assert_eq!(
            wb.record_crash(Duration::from_secs(120)),
            WatchdogAction::RestartImmediate { delay: Duration::from_secs(3) }
        );
        assert_eq!(
            wb.record_crash(Duration::from_secs(120)),
            WatchdogAction::RestartImmediate { delay: Duration::from_secs(15) }
        );
        assert_eq!(
            wb.record_crash(Duration::from_secs(120)),
            WatchdogAction::RestartImmediate { delay: Duration::from_secs(45) }
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
