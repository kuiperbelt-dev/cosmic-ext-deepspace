//! How far a scan is and how long it has left, from the entry count the
//! scan is expected to reach.

use crate::disks;
use crate::fs_filter::MountTable;
use crate::history::Snapshot;
use crate::size::SizeMode;
use std::path::Path;
use std::time::Duration;

/// The bar stops here until the walk ends, so a folder that grew since the
/// count was taken holds near the end instead of overflowing.
pub const HOLD: f32 = 0.99;
/// No time estimate before the scan has run this long.
pub const ETA_MIN_ELAPSED: Duration = Duration::from_secs(3);
/// No time estimate before this share is done.
pub const ETA_MIN_FRACTION: f32 = 0.05;
/// How much of each new sample enters the smoothed estimate.
const SMOOTHING: f64 = 0.2;

/// Where the expected count comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// The used inodes of the file system being scanned.
    Disk,
    /// The same folder's last scan.
    LastScan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expected {
    pub entries: u64,
    pub basis: Basis,
}

/// What a scan should reach, from what is known about it. Pure.
///
/// - A whole disk read as administrator reads everything, so its used
///   inodes (`inodes`, `None` when unknown or not meaningful) are the total.
/// - A whole disk read as a normal user cannot reach every inode, so only
///   the last scan of it (`last`) is a fair measure.
/// - A folder read as administrator sees more than any normal scan of it
///   did, so there is no total at all.
/// - Any other folder uses its last scan.
pub fn choose_expected(
    whole_disk: bool,
    admin: bool,
    inodes: Option<u64>,
    last: Option<u64>,
) -> Option<Expected> {
    let disk = |entries| Expected {
        entries,
        basis: Basis::Disk,
    };
    let last_scan = |entries| Expected {
        entries,
        basis: Basis::LastScan,
    };
    match (whole_disk, admin) {
        (true, true) => inodes.map(disk).or(last.map(last_scan)),
        (false, true) => None,
        (_, false) => last.map(last_scan),
    }
}

/// Whether a scan of `root` is of a whole file system, and the inodes it
/// uses when those count what is under `root`: not for a bind mount or
/// sub-volume, which show part of a larger file system.
fn disk_inodes(
    mounts: &MountTable,
    root: &Path,
    cross_mounts: bool,
    used_inodes: impl Fn(&Path) -> Option<u64>,
) -> (bool, Option<u64>) {
    let whole_disk = !cross_mounts && mounts.is_mountpoint(root);
    let inodes = (whole_disk && !mounts.is_partial_mount(root))
        .then(|| used_inodes(root))
        .flatten();
    (whole_disk, inodes)
}

/// What a scan of `root` should reach. A whole file system (the root is its
/// mount point and other mounts are skipped) counts as a disk, unless the
/// mount is a bind mount or sub-volume, whose inode counts are those of the
/// whole source file system. One `statvfs` and one history read, no walk.
/// `admin` is a scan run as root; see `choose_expected` for the rule.
pub fn expected_for(
    root: &Path,
    cross_mounts: bool,
    admin: bool,
    history: &Path,
    mode: SizeMode,
) -> Option<Expected> {
    let mounts = MountTable::from_proc().unwrap_or_default();
    let (whole_disk, inodes) = disk_inodes(&mounts, root, cross_mounts, disks::used_inodes);
    let last = Snapshot::load_all(history, root)
        .into_iter()
        .find(|s| s.mode == mode && s.entries > 0)
        .map(|s| s.entries);
    choose_expected(whole_disk, admin, inodes, last)
}

/// The share of the walk done, `None` without an expected count. Below 1
/// until `done`, which gives exactly 1.
pub fn fraction(seen: u64, expected: Option<u64>, done: bool) -> Option<f32> {
    let expected = expected.filter(|&e| e > 0)?;
    if done {
        return Some(1.0);
    }
    Some(((seen as f64 / expected as f64) as f32).min(HOLD))
}

/// Remaining time, smoothed so the text does not jump between updates.
#[derive(Clone, Copy, Debug, Default)]
pub struct Remaining {
    /// Smoothed seconds left, and the elapsed seconds of that sample.
    last: Option<(f64, f64)>,
}

impl Remaining {
    /// The estimate after a sample of the walk, `None` while there is too
    /// little to go on: no expected count, a young scan, a small share done,
    /// or a walk that has already reached the count.
    pub fn update(
        &mut self,
        seen: u64,
        expected: Option<u64>,
        elapsed: Duration,
    ) -> Option<Duration> {
        let expected = expected.filter(|&e| e > 0)?;
        let frac = fraction(seen, Some(expected), false)?;
        let secs = elapsed.as_secs_f64();
        if elapsed < ETA_MIN_ELAPSED || frac < ETA_MIN_FRACTION || seen >= expected {
            return None;
        }
        let raw = (expected - seen) as f64 * secs / seen as f64;
        let smoothed = match self.last {
            Some((prev, at)) if secs >= at => {
                let carried = (prev - (secs - at)).max(0.0);
                carried + SMOOTHING * (raw - carried)
            }
            _ => raw,
        };
        self.last = Some((smoothed, secs));
        Some(Duration::from_secs_f64(smoothed))
    }
}

/// "About 20 s left", "About 2 min left". Seconds round up to 5, minutes up
/// to whole minutes.
pub fn left_text(left: Duration) -> String {
    let secs = left.as_secs_f64().ceil() as u64;
    let five = secs.div_ceil(5).max(1) * 5;
    if five < 60 {
        format!("About {five} s left")
    } else if secs < 3600 {
        format!("About {} min left", secs.div_ceil(60))
    } else {
        format!("About {} h left", secs.div_ceil(3600))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn estimate_follows_the_rate_so_far() {
        // Half done in 10 s: 10 s left.
        let left = Remaining::default().update(500, Some(1000), s(10)).unwrap();
        assert!((left.as_secs_f64() - 10.0).abs() < 1e-6);
        // A quarter done in 10 s: 30 s left.
        let left = Remaining::default().update(250, Some(1000), s(10)).unwrap();
        assert!((left.as_secs_f64() - 30.0).abs() < 1e-6);
    }

    fn saved(dir: &Path, root: &str, time: u64, mode: SizeMode, entries: u64) {
        Snapshot {
            root: root.into(),
            time,
            mode,
            entries,
            folders: Vec::new(),
        }
        .save(dir)
        .unwrap();
    }

    #[test]
    fn a_folder_uses_its_newest_scan_of_the_same_mode() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("data");
        std::fs::create_dir(&root).unwrap();
        let r = root.to_str().unwrap();
        let h = d.path().join("h");
        saved(&h, r, 1, SizeMode::Allocated, 100);
        saved(&h, r, 3, SizeMode::Allocated, 300);
        saved(&h, r, 4, SizeMode::Apparent, 400);
        saved(&h, "/elsewhere", 5, SizeMode::Allocated, 500);
        assert_eq!(
            expected_for(&root, false, false, &h, SizeMode::Allocated),
            Some(Expected {
                entries: 300,
                basis: Basis::LastScan
            })
        );
    }
}
