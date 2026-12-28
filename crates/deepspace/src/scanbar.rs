//! The state behind a scan's progress bar: how far along it is, and the
//! time left, when the scan has an expected size.

use scanner::{fraction, left_text, Basis, Expected, Remaining};
use std::time::Duration;

#[derive(Clone, Debug, Default)]
pub struct ScanBar {
    /// `None` while the expected size is unknown: the bar then just moves.
    pub fraction: Option<f32>,
    pub left: Option<Duration>,
    pub basis: Option<Basis>,
    remaining: Remaining,
}

impl ScanBar {
    /// Takes a new sample of a scan that is still running.
    pub fn update(&mut self, seen: u64, expected: Option<Expected>, elapsed: Duration) {
        let count = expected.map(|e| e.entries);
        self.fraction = fraction(seen, count, false);
        self.basis = expected.map(|e| e.basis);
        self.left = self.remaining.update(seen, count, elapsed);
    }

    /// The line under the bar: the time left, once there is an estimate.
    pub fn left_text(&self) -> Option<String> {
        self.left.map(left_text)
    }

    /// What the estimate rests on, worth saying only for a folder.
    pub fn basis_text(&self) -> Option<&'static str> {
        match self.basis? {
            Basis::LastScan => Some("Compared with the last scan"),
            Basis::Disk => None,
        }
    }
}
