//! Work done with administrator rights: `dspace-scan` and `dspace-remove`
//! run through pkexec, and their output comes back on a pipe.

use scanner::{Expected, Target, Tree};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Where the package installs the helpers; the polkit policy names these
/// paths.
const HELPER_DIR: &str = "/usr/libexec/cosmic-ext-deepspace";

/// One of the helper programs: installed, or next to this program in a
/// build tree. pkexec needs a full path.
pub fn helper_path(name: &str) -> Option<PathBuf> {
    let beside = std::env::current_exe().ok()?.parent()?.join(name);
    [Path::new(HELPER_DIR).join(name), beside]
        .into_iter()
        .find(|p| p.is_file())
}

fn start(name: &str, args: &[&std::ffi::OsStr], stdin: Stdio) -> Result<Child, String> {
    let program = helper_path(name).ok_or_else(|| {
        cosmic_ext_log::error!("helper-missing", "The helper program {name} was not found");
        "Deepspace is not fully installed. Install it again.".to_string()
    })?;
    Command::new("pkexec")
        .arg(&program)
        .args(args)
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            cosmic_ext_log::error!("pkexec-failed", "pkexec could not be started: {e}");
            "The password window could not be opened.".to_string()
        })
}

const NOT_READ: &str = "The folder could not be read as administrator.";
const NOT_DELETED: &str = "Not deleted.";

/// What to say, from pkexec's exit code. The helper's last words go to the
/// log, without paths.
fn why(code: Option<i32>, stderr: &[u8], fallback: &str, not_done: &str) -> String {
    match code {
        Some(126) => "Not authorized, so nothing was done.".into(),
        Some(127) => {
            "The administrator password was not accepted or could not be asked for.".into()
        }
        _ => {
            let said = String::from_utf8_lossy(stderr);
            let last = said.trim().lines().last().unwrap_or(fallback);
            cosmic_ext_log::error!(
                "admin-failed",
                "The administrator step failed: {}",
                without_paths(last)
            );
            not_done.into()
        }
    }
}

fn without_paths(line: &str) -> String {
    let words = line.split(' ');
    let kept = words.map(|w| if w.contains('/') { "<path>" } else { w });
    kept.collect::<Vec<_>>().join(" ")
}

/// Consecutive failed reads of the helper's stderr before giving up on it.
const MAX_READ_ERRORS: u32 = 3;

/// Reads the helper's stderr to its end: progress lines go to `progress`,
/// everything else is returned for an error message.
fn drain_stderr(input: impl BufRead, progress: &ScanProgress) -> Vec<u8> {
    let mut kept = Vec::new();
    let mut errors = 0;
    for line in input.split(b'\n') {
        // A failed read must not stop the draining: a helper whose stderr
        // pipe fills up blocks, and the tree on stdout is never finished.
        let Ok(line) = line else {
            errors += 1;
            if errors >= MAX_READ_ERRORS {
                break;
            }
            continue;
        };
        match scanner::parse_progress_line(&String::from_utf8_lossy(&line)) {
            Some(n) => {
                progress.start_clock();
                progress.seen.store(n, Relaxed);
            }
            None => {
                kept.extend_from_slice(&line);
                kept.push(b'\n');
            }
        }
    }
    kept
}

/// How far a scan run as root has come, written by the thread that reads
/// the helper and read by the screen.
#[derive(Default)]
pub struct ScanProgress {
    pub seen: AtomicU64,
    pub expected: Mutex<Option<Expected>>,
    /// When the helper's first progress line arrived, which is when the scan
    /// itself began: the password prompt before it is not scan time.
    started: Mutex<Option<Instant>>,
}

impl ScanProgress {
    fn start_clock(&self) {
        self.started
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get_or_insert_with(Instant::now);
    }

    /// Time since the helper began reporting, zero before it has.
    pub fn elapsed(&self) -> Duration {
        self.started
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .map_or(Duration::ZERO, |t| t.elapsed())
    }

    pub fn expected(&self) -> Option<Expected> {
        *self.expected.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Runs the scan as root and reads its tree. The error is for the user.
pub fn scan(root: &Path, progress: &ScanProgress) -> Result<(Tree, Duration), String> {
    let started = Instant::now();
    let args = [
        "--tree".as_ref(),
        "--progress".as_ref(),
        "--quiet".as_ref(),
        "--".as_ref(),
        root.as_os_str(),
    ];
    let mut child = start("dspace-scan", &args, Stdio::null())?;
    let stdout = child.stdout.take().expect("piped stdout");
    // Stderr drains on its own thread, so a talkative helper never blocks
    // while the tree is read. Its progress lines feed `progress`; the rest
    // is kept for an error message.
    let stderr = child.stderr.take().expect("piped stderr");
    let (tree, said) = std::thread::scope(|scope| {
        let said = scope.spawn(|| drain_stderr(BufReader::new(stderr), progress));
        let tree = Tree::read_from(&mut BufReader::with_capacity(1 << 20, stdout));
        (tree, said.join().unwrap_or_default())
    });
    let status = child.wait().map_err(|e| {
        cosmic_ext_log::error!(
            "admin-scan-failed",
            "The administrator scan did not end: {e}"
        );
        NOT_READ.to_string()
    })?;
    match (tree, status.code()) {
        (Ok(tree), Some(0)) => Ok((tree, started.elapsed())),
        (Err(e), code) => Err(why(code, &said, &e.to_string(), NOT_READ)),
        (Ok(_), code) => Err(why(code, &said, "it ended early", NOT_READ)),
    }
}

/// The helper's answers, each item's path with its error (`None` when it
/// was deleted), and what went wrong, if anything did. Answers given before
/// a failure still count.
pub type Answers = (Vec<scanner::elevated::Answer>, Option<String>);

/// Deletes `targets` permanently as root.
pub fn remove(targets: &[Target]) -> Answers {
    let mut child = match start("dspace-remove", &[], Stdio::piped()) {
        Ok(c) => c,
        Err(e) => return (Vec::new(), Some(e)),
    };
    let request = scanner::elevated::request(targets);
    let mut stdin = child.stdin.take().expect("piped stdin");
    // Written on its own thread so a full pipe in either direction can't
    // stall both programs.
    let writer = std::thread::spawn(move || stdin.write_all(&request));
    let stdout = child.stdout.take().expect("piped stdout");
    let (answers, broken) = scanner::elevated::replies(BufReader::new(stdout));
    let _ = writer.join();
    let out = match child.wait_with_output() {
        Ok(o) => o,
        Err(e) => {
            cosmic_ext_log::error!(
                "admin-removal-failed",
                "The administrator removal did not end: {e}"
            );
            return (answers, Some(NOT_DELETED.into()));
        }
    };
    let error = match (broken, out.status.code()) {
        (None, Some(0)) => None,
        (Some(e), code) => Some(why(code, &out.stderr, &e.to_string(), NOT_DELETED)),
        (None, code) => Some(why(code, &out.stderr, "it ended early", NOT_DELETED)),
    };
    (answers, error)
}

#[cfg(test)]
mod tests {
    use super::{drain_stderr, ScanProgress};
    use std::sync::atomic::Ordering::Relaxed;

    #[test]
    fn the_helpers_progress_lines_feed_the_count_and_the_rest_is_kept() {
        let p = ScanProgress::default();
        let said = drain_stderr(
            &b"progress 10\nwarming up\nprogress 250\ndspace-scan: boom\n"[..],
            &p,
        );
        assert_eq!(p.seen.load(Relaxed), 250);
        assert_eq!(said, b"warming up\ndspace-scan: boom\n");
    }
}
