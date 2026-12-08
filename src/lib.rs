#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pipe progress monitoring — rate, ETA, and percentage accounting.
//!
//! [`Progress`] is the pure accounting core (bytes, elapsed, rate,
//! ETA); [`human_size`] formats IEC/SI sizes for display. The CLI in
//! `main.rs` drives stdin/stdout through it.

use std::time::{Duration, Instant};

/// Progress accounting for a single transfer.
#[derive(Debug)]
pub struct Progress {
    name: String,
    total: Option<u64>,
    done: u64,
    start: Instant,
    last: Instant,
    last_bytes: u64,
    /// Smoothed bytes-per-second (exponential average, alpha 0.3).
    rate: f64,
}

impl Progress {
    /// Create a monitor for `name`; `total` is the expected byte count
    /// when known (e.g. from `-s`), `None` for open-ended pipes.
    pub fn new(name: impl Into<String>, total: Option<u64>) -> Self {
        let now = Instant::now();
        Self {
            name: name.into(),
            total,
            done: 0,
            start: now,
            last: now,
            last_bytes: 0,
            rate: 0.0,
        }
    }

    /// Bytes transferred so far.
    pub fn done(&self) -> u64 {
        self.done
    }

    /// Expected total, if known.
    pub fn total(&self) -> Option<u64> {
        self.total
    }

    /// Name shown in the status line.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Elapsed wall time.
    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    /// Record `n` more bytes transferred; call periodically (per chunk
    /// is fine — the rate average smooths it).
    pub fn advance(&mut self, n: u64) {
        self.done += n;
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f64();
        if dt > 0.0 {
            let inst = (self.done - self.last_bytes) as f64 / dt;
            // Exponential smoothing; seed on first sample.
            self.rate = if self.rate == 0.0 {
                inst
            } else {
                0.7 * self.rate + 0.3 * inst
            };
            self.last = now;
            self.last_bytes = self.done;
        }
    }

    /// Current smoothed rate in bytes/second.
    pub fn rate(&self) -> f64 {
        self.rate
    }

    /// Average rate over the whole run (bytes/elapsed).
    pub fn avg_rate(&self) -> f64 {
        let e = self.elapsed().as_secs_f64();
        if e > 0.0 {
            self.done as f64 / e
        } else {
            0.0
        }
    }

    /// Fraction complete in 0.0..=1.0, when total is known.
    pub fn fraction(&self) -> Option<f64> {
        self.total.map(|t| (self.done as f64 / t as f64).min(1.0))
    }

    /// Estimated seconds remaining, when total and rate are known.
    pub fn eta(&self) -> Option<Duration> {
        let total = self.total?;
        if self.done >= total || self.rate <= 0.0 {
            return Some(Duration::ZERO);
        }
        let remaining = (total - self.done) as f64 / self.rate;
        Some(Duration::from_secs_f64(remaining.max(0.0)))
    }
}

/// Format a byte count as IEC (`KiB`, `MiB`, ...) with one decimal.
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{} B", bytes)
    } else {
        format!("{v:.1} {}", UNITS[i])
    }
}

/// Format bytes/second the same way.
pub fn human_rate(bps: f64) -> String {
    human_size(bps.max(0.0) as u64) + "/s"
}

/// Format a duration compactly: `SS`, `MM:SS`, or `HH:MM:SS`.
pub fn human_duration(d: Duration) -> String {
    let s = d.as_secs();
    let (h, m, sec) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{h:02}:{m:02}:{sec:02}")
    } else if m > 0 {
        format!("{m:02}:{sec:02}")
    } else {
        format!("{sec:02}")
    }
}

/// One-line status snapshot for display.
pub fn status_line(p: &Progress) -> String {
    let mut s = format!(
        "{}: {} {} {}",
        p.name(),
        human_size(p.done()),
        human_rate(if p.rate() > 0.0 {
            p.rate()
        } else {
            p.avg_rate()
        }),
        human_duration(p.elapsed())
    );
    if let Some(f) = p.fraction() {
        s.push_str(&format!(" {:>5.1}%", f * 100.0));
    }
    if let Some(eta) = p.eta() {
        if p.fraction().is_some() {
            s.push_str(&format!(" ETA {}", human_duration(eta)));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_sizes_aaa() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(2048), "2.0 KiB");
        assert_eq!(human_size(5 * 1024 * 1024), "5.0 MiB");
        assert_eq!(human_size(3 * 1024 * 1024 * 1024), "3.0 GiB");
    }

    #[test]
    fn progress_accounting_aaa() {
        let mut p = Progress::new("test", Some(1000));
        p.advance(500);
        assert_eq!(p.done(), 500);
        assert_eq!(p.fraction(), Some(0.5));
        assert!(p.rate() >= 0.0);
        p.advance(500);
        assert_eq!(p.fraction(), Some(1.0));
        assert_eq!(p.eta(), Some(Duration::ZERO));
    }

    #[test]
    fn open_ended_no_eta_aaa() {
        let mut p = Progress::new("pipe", None);
        p.advance(100);
        assert_eq!(p.fraction(), None);
        assert_eq!(p.eta(), None);
        let line = status_line(&p);
        assert!(line.contains("pipe:"));
        assert!(line.contains("/s"));
    }

    #[test]
    fn duration_format_aaa() {
        assert_eq!(human_duration(Duration::from_secs(5)), "05");
        assert_eq!(human_duration(Duration::from_secs(125)), "02:05");
        assert_eq!(human_duration(Duration::from_secs(3725)), "01:02:05");
    }

    #[test]
    fn fraction_clamped_aaa() {
        let mut p = Progress::new("x", Some(100));
        p.advance(150);
        assert_eq!(p.fraction(), Some(1.0));
    }
}
