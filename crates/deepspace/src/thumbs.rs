//! Thumbnails for the details panel, through the freedesktop Thumbnail
//! Managing Standard: cached thumbnails are reused, missing ones come from
//! the thumbnailers installed on the system, and plain images are scaled
//! in process. Nothing is written outside the thumbnail cache. External
//! thumbnailers parse whatever file was selected, so they run only inside
//! bubblewrap (`bwrap`).

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, UNIX_EPOCH};

/// Wall-clock limit for one thumbnailer run.
const TIMEOUT: Duration = Duration::from_secs(5);
/// Edge of the large thumbnail size in the standard.
const LARGE: u32 = 256;
/// Images above this size are not decoded in process.
const MAX_DECODE: u64 = 100 << 20;
/// At most this many matching thumbnailers are tried for one file.
const MAX_TRIES: usize = 3;
/// Failure records of this program live in this folder under `fail/`.
const FAIL_APP: &str = "cosmic-ext-deepspace";
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Where thumbnails are cached and thumbnailers are installed.
pub struct Dirs {
    pub cache: PathBuf,
    pub thumbnailers: Vec<PathBuf>,
    /// Folders searched for `bwrap`.
    pub path: Vec<PathBuf>,
}

impl Dirs {
    pub fn system() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        let xdg = |var: &str, fallback: &str| {
            std::env::var_os(var)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .unwrap_or_else(|| home.join(fallback))
        };
        Dirs {
            cache: xdg("XDG_CACHE_HOME", ".cache").join("thumbnails"),
            thumbnailers: vec![
                PathBuf::from("/usr/share/thumbnailers"),
                PathBuf::from("/usr/local/share/thumbnailers"),
                xdg("XDG_DATA_HOME", ".local/share").join("thumbnailers"),
            ],
            path: std::env::var_os("PATH")
                .map(|p| std::env::split_paths(&p).collect())
                .unwrap_or_default(),
        }
    }
}

/// The path of a valid thumbnail of `path` in the cache, made first when
/// there is none. `None` when the file has no thumbnail.
pub fn thumbnail(dirs: &Dirs, path: &Path) -> Option<PathBuf> {
    let meta = std::fs::metadata(path).ok().filter(|m| m.is_file())?;
    let mtime = meta
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs();
    let uri = crate::actions::file_uri(path);
    let name = format!("{:x}.png", md5::compute(uri.as_bytes()));
    for size in ["large", "normal"] {
        let cached = dirs.cache.join(size).join(&name);
        if is_valid(&cached, mtime, meta.len()) {
            return Some(cached);
        }
    }
    let session_key = format!("{name}:{mtime}");
    if has_failed(&dirs.cache, &name, mtime) || session_failures().contains(&session_key) {
        return None;
    }
    let out = dirs.cache.join("large").join(&name);
    let stamps = [
        ("Thumb::URI", uri.as_str()),
        ("Thumb::MTime", &mtime.to_string()),
    ];
    let work = out.with_file_name(format!(".deepspace-{}", std::process::id()));
    let tmp = work.join(&name);
    let mime = mime_guess::from_path(path)
        .first()
        .map(|m| m.essence_str().to_string());
    let (mut made, mut tried, mut timed_out, mut sandbox_failed) = (false, false, false, false);
    if let Some(mime) = mime.as_deref() {
        let matches = thumbnailers_for(&dirs.thumbnailers, mime);
        let bwrap = if matches.is_empty() {
            None
        } else {
            prepare_dir(&work).ok()?;
            find_bwrap(&dirs.path).filter(|b| sandbox_works(b, &work))
        };
        for t in matches.iter().take(MAX_TRIES).filter(|_| bwrap.is_some()) {
            let _ = std::fs::remove_dir_all(&work);
            prepare_dir(&work).ok()?;
            tried = true;
            let run = run_thumbnailer(t, path, &tmp, LARGE, TIMEOUT, bwrap.as_deref()?);
            timed_out |= run == Run::TimedOut;
            sandbox_failed |= run == Run::Sandbox;
            if run == Run::Made && stamp_file(&tmp, &stamps) {
                made = true;
                break;
            }
        }
        if !made && mime.starts_with("image/") && meta.len() <= MAX_DECODE {
            prepare_dir(&work).ok()?;
            tried = true;
            made = decode_scaled(path, &tmp, &stamps);
        }
    }
    let placed = made && std::fs::rename(&tmp, &out).is_ok();
    let _ = std::fs::remove_dir_all(&work);
    if placed {
        return Some(out);
    }
    // A file nothing was tried on, or a run that only ran out of time, may
    // work later.
    if sandbox_failed {
        session_failures().insert(session_key);
    } else if tried && !timed_out {
        record_failure(&dirs.cache, &name, &stamps);
    }
    None
}

/// Only one thumbnail is made at a time, the newest request first.
static JOB: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The thumbnail of `path` as RGBA pixels, made in the system cache. Gives
/// up without work when a request newer than `request` has been made.
pub fn load_current(
    path: &Path,
    request: u64,
    newest: &std::sync::atomic::AtomicU64,
) -> Option<(u32, u32, Vec<u8>)> {
    let _one_at_a_time = JOB.lock().unwrap_or_else(|e| e.into_inner());
    if newest.load(std::sync::atomic::Ordering::SeqCst) != request {
        return None;
    }
    load_rgba(&thumbnail(&Dirs::system(), path)?)
}

/// The thumbnail as 8-bit RGBA pixels.
pub fn load_rgba(png: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::open(png).ok()?.into_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}

fn prepare_dir(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
}

fn is_valid(thumb: &Path, mtime: u64, size: u64) -> bool {
    let Some(text) = std::fs::read(thumb).ok().and_then(|b| text_chunks(&b)) else {
        return false;
    };
    text.get("Thumb::MTime")
        .is_some_and(|m| *m == mtime.to_string())
        && text
            .get("Thumb::Size")
            .is_none_or(|s| *s == size.to_string())
}

/// Another program may have recorded the failure; the record counts when
/// it was made for this version of the file.
fn has_failed(cache: &Path, name: &str, mtime: u64) -> bool {
    let Ok(apps) = std::fs::read_dir(cache.join("fail")) else {
        return false;
    };
    apps.flatten().any(|app| {
        std::fs::read(app.path().join(name))
            .ok()
            .and_then(|b| text_chunks(&b))
            .and_then(|t| t.get("Thumb::MTime").cloned())
            .is_some_and(|m| m == mtime.to_string())
    })
}

fn record_failure(cache: &Path, name: &str, stamps: &[(&str, &str)]) {
    let dir = cache.join("fail").join(FAIL_APP);
    if prepare_dir(&dir).is_err() {
        return;
    }
    let mut png = Vec::new();
    let px = image::RgbaImage::new(1, 1);
    let encoded = image::DynamicImage::ImageRgba8(px)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png);
    if encoded.is_ok() {
        if let Some(png) = add_text_chunks(&png, stamps) {
            let _ = write_private(&dir.join(name), &png);
        }
    }
}

/// Scales an image down to the large size and writes it with `stamps`.
fn decode_scaled(src: &Path, tmp: &Path, stamps: &[(&str, &str)]) -> bool {
    let Ok(img) = image::open(src) else {
        return false;
    };
    let img = if img.width() > LARGE || img.height() > LARGE {
        img.thumbnail(LARGE, LARGE)
    } else {
        img
    };
    let mut png = Vec::new();
    if img
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .is_err()
    {
        return false;
    }
    add_text_chunks(&png, stamps).is_some_and(|png| write_private(tmp, &png).is_ok())
}

/// Writes `bytes` to a file only the owner can read.
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    f.write_all(bytes)
}

/// Adds the missing `stamps` to the PNG at `file`, in place.
fn stamp_file(file: &Path, stamps: &[(&str, &str)]) -> bool {
    let Ok(bytes) = std::fs::read(file) else {
        return false;
    };
    add_text_chunks(&bytes, stamps).is_some_and(|b| write_private(file, &b).is_ok())
}

/// Calls `f(chunk type, data)` for each chunk, `None` when `png` is not a PNG.
fn for_each_chunk<'a>(png: &'a [u8], mut f: impl FnMut(usize, &'a [u8], &'a [u8])) -> Option<()> {
    if png.get(..8)? != PNG_SIGNATURE {
        return None;
    }
    let mut at = 8;
    while at + 12 <= png.len() {
        let len = u32::from_be_bytes(png[at..at + 4].try_into().ok()?) as usize;
        let end = at.checked_add(12 + len)?;
        if end > png.len() {
            return None;
        }
        f(at, &png[at + 4..at + 8], &png[at + 8..at + 8 + len]);
        at = end;
    }
    Some(())
}

/// The tEXt chunks of a PNG; `None` when it is not one.
fn text_chunks(png: &[u8]) -> Option<HashMap<String, String>> {
    let mut map = HashMap::new();
    for_each_chunk(png, |_, kind, data| {
        if kind == b"tEXt" {
            if let Some(nul) = data.iter().position(|&b| b == 0) {
                let key = data[..nul].iter().map(|&b| b as char).collect();
                let value = data[nul + 1..].iter().map(|&b| b as char).collect();
                map.insert(key, value);
            }
        }
    })?;
    Some(map)
}

/// `png` with a tEXt chunk for each of `stamps` it lacks, after the header.
fn add_text_chunks(png: &[u8], stamps: &[(&str, &str)]) -> Option<Vec<u8>> {
    let have = text_chunks(png)?;
    let mut ihdr_end = None;
    for_each_chunk(png, |at, kind, data| {
        if kind == b"IHDR" {
            ihdr_end = Some(at + 12 + data.len());
        }
    })?;
    let at = ihdr_end?;
    let mut out = png[..at].to_vec();
    for (key, value) in stamps.iter().filter(|(k, _)| !have.contains_key(*k)) {
        let mut data = key.as_bytes().to_vec();
        data.push(0);
        data.extend(value.bytes());
        out.extend((data.len() as u32).to_be_bytes());
        let mut crc = crc32fast::Hasher::new();
        crc.update(b"tEXt");
        crc.update(&data);
        out.extend(b"tEXt");
        out.extend(&data);
        out.extend(crc.finalize().to_be_bytes());
    }
    out.extend(&png[at..]);
    Some(out)
}

/// One `*.thumbnailer` file.
#[derive(Debug, PartialEq)]
pub struct Thumbnailer {
    pub try_exec: Option<String>,
    pub exec: String,
    pub mimes: Vec<String>,
}

pub fn parse_thumbnailer(text: &str) -> Option<Thumbnailer> {
    let mut in_entry = false;
    let (mut try_exec, mut exec, mut mimes) = (None, None, Vec::new());
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Thumbnailer Entry]";
        } else if in_entry {
            match line.split_once('=').map(|(k, v)| (k.trim(), v.trim())) {
                Some(("TryExec", v)) => try_exec = Some(v.to_string()),
                Some(("Exec", v)) => exec = Some(v.to_string()),
                Some(("MimeType", v)) => {
                    mimes = v
                        .split(';')
                        .filter(|m| !m.is_empty())
                        .map(String::from)
                        .collect()
                }
                _ => {}
            }
        }
    }
    Some(Thumbnailer {
        try_exec,
        exec: exec?,
        mimes,
    })
}

impl Thumbnailer {
    /// The program is installed (its `TryExec`, when it names one).
    fn available(&self) -> bool {
        let Some(exe) = &self.try_exec else {
            return true;
        };
        if exe.contains('/') {
            return Path::new(exe).is_file();
        }
        std::env::var_os("PATH")
            .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(exe).is_file()))
    }

    /// The command line with `%i %o %s %u %%` filled in. Each word stays
    /// one argument, so no shell sees a file name, and a path that is not
    /// UTF-8 is passed as it is.
    pub fn command(&self, input: &Path, output: &Path, size: u32) -> Vec<OsString> {
        let uri = crate::actions::file_uri(input);
        split_words(&self.exec)
            .into_iter()
            .map(|word| {
                let mut out: Vec<u8> = Vec::new();
                let mut chars = word.chars();
                while let Some(c) = chars.next() {
                    if c != '%' {
                        out.extend(c.to_string().bytes());
                        continue;
                    }
                    match chars.next() {
                        Some('i') => out.extend(input.as_os_str().as_bytes()),
                        Some('o') => out.extend(output.as_os_str().as_bytes()),
                        Some('s') => out.extend(size.to_string().bytes()),
                        Some('u') => out.extend(uri.bytes()),
                        Some('%') => out.push(b'%'),
                        Some(other) => {
                            out.push(b'%');
                            out.extend(other.to_string().bytes())
                        }
                        None => out.push(b'%'),
                    }
                }
                OsString::from_vec(out)
            })
            .collect()
    }
}

/// Splits on whitespace; double and single quotes group words.
fn split_words(s: &str) -> Vec<String> {
    let (mut words, mut cur, mut quote, mut open) = (Vec::new(), String::new(), None, false);
    for c in s.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => cur.push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                open = true;
            }
            (None, c) if c.is_whitespace() => {
                if open || !cur.is_empty() {
                    words.push(std::mem::take(&mut cur));
                    open = false;
                }
            }
            (None, c) => cur.push(c),
        }
    }
    if open || !cur.is_empty() {
        words.push(cur);
    }
    words
}

/// Installed thumbnailers for `mime`, in file name order per folder.
fn thumbnailers_for(dirs: &[PathBuf], mime: &str) -> Vec<Thumbnailer> {
    let mut out = Vec::new();
    for dir in dirs {
        let Ok(rd) = std::fs::read_dir(dir) else {
            continue;
        };
        let mut files: Vec<_> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "thumbnailer"))
            .collect();
        files.sort();
        for f in files {
            let parsed = std::fs::read_to_string(&f)
                .ok()
                .and_then(|t| parse_thumbnailer(&t));
            if let Some(t) = parsed.filter(|t| t.mimes.iter().any(|m| m == mime) && t.available()) {
                out.push(t);
            }
        }
    }
    out
}

/// How a thumbnailer run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    Made,
    Failed,
    TimedOut,
    /// `bwrap` itself could not set up the sandbox.
    Sandbox,
}

/// The first executable `bwrap` in `path`.
fn find_bwrap(path: &[PathBuf]) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    path.iter().map(|d| d.join("bwrap")).find(|p| {
        std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

/// Host folders a thumbnailer may read, as far as they exist.
const READABLE: [&str; 11] = [
    "/usr", "/etc", "/lib", "/lib32", "/lib64", "/libx32", "/bin", "/sbin", "/opt", "/nix", "/snap",
];

/// The `bwrap` arguments that confine a thumbnailer: no network, no other
/// processes, the system folders and the input read-only, and `work` the
/// only place it can write.
fn sandbox_args(input: Option<&Path>, work: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = [
        "--unshare-all",
        "--die-with-parent",
        "--new-session",
        "--clearenv",
        "--setenv",
        "PATH",
        "/usr/bin:/bin",
        "--proc",
        "/proc",
        "--dev",
        "/dev",
    ]
    .map(OsString::from)
    .to_vec();
    for dir in READABLE.iter().filter(|d| Path::new(d).exists()) {
        args.extend(["--ro-bind", dir, dir].map(OsString::from));
    }
    if let Some(input) = input {
        args.extend(
            [
                OsStr::new("--ro-bind"),
                input.as_os_str(),
                input.as_os_str(),
            ]
            .map(OsString::from),
        );
    }
    args.extend([OsStr::new("--bind"), work.as_os_str(), work.as_os_str()].map(OsString::from));
    args.push("--".into());
    args
}

/// Runs `t` inside `bwrap` and reports whether it left a file at `output`.
/// The process group is killed at `limit`.
fn run_thumbnailer(
    t: &Thumbnailer,
    input: &Path,
    output: &Path,
    size: u32,
    limit: Duration,
    bwrap: &Path,
) -> Run {
    let words = t.command(input, output, size);
    if words.is_empty() {
        return Run::Failed;
    }
    let work = output.parent().unwrap_or(Path::new("/"));
    let Ok(mut child) = Command::new(bwrap)
        .args(sandbox_args(Some(input), work))
        .args(words)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
    else {
        return Run::Failed;
    };
    let errors = child.stderr.take().map(|pipe| {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(drain_capped(pipe, STDERR_KEPT));
        });
        rx
    });
    let start = std::time::Instant::now();
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status.success()),
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(20)),
            Ok(None) => break None,
            Err(_) => break Some(false),
        }
    };
    let Some(exited_ok) = ended else {
        // SAFETY: signals the process group this call created.
        unsafe { libc::kill(-(child.id() as i32), libc::SIGKILL) };
        let _ = child.wait();
        return Run::TimedOut;
    };
    if exited_ok && output.is_file() {
        Run::Made
    } else if errors
        .and_then(|rx| rx.recv_timeout(Duration::from_millis(500)).ok())
        .is_some_and(|text| says_sandbox_failed(&text))
    {
        Run::Sandbox
    } else {
        Run::Failed
    }
}

/// How much of a thumbnailer's stderr is kept.
const STDERR_KEPT: usize = 8 * 1024;

/// Reads `reader` to its end so the writer never blocks, keeping only the
/// first `keep` bytes.
fn drain_capped(mut reader: impl std::io::Read, keep: usize) -> String {
    let mut kept = Vec::new();
    let mut buf = [0u8; 8192];
    while let Ok(n) = reader.read(&mut buf) {
        if n == 0 {
            break;
        }
        let room = keep.saturating_sub(kept.len());
        kept.extend_from_slice(&buf[..n.min(room)]);
    }
    String::from_utf8_lossy(&kept).into_owned()
}

/// `bwrap` reports its own errors with a `bwrap:` prefix.
fn says_sandbox_failed(stderr: &str) -> bool {
    stderr.lines().any(|l| l.starts_with("bwrap:"))
}

/// How long a failed sandbox probe stands before `bwrap` is probed again.
const REPROBE_AFTER: Duration = Duration::from_secs(60);

/// Whether a probe made at `probed_at` still stands at `now`: a success
/// stands for the session, a failure for `REPROBE_AFTER`.
fn probe_stands(worked: bool, probed_at: std::time::Instant, now: std::time::Instant) -> bool {
    worked || now.saturating_duration_since(probed_at) < REPROBE_AFTER
}

/// Whether `bwrap` can start the sandbox at all. A success is kept for the
/// session; a failure is tried again after `REPROBE_AFTER`.
fn sandbox_works(bwrap: &Path, work: &Path) -> bool {
    type Probes = HashMap<PathBuf, (bool, std::time::Instant)>;
    static PROBED: std::sync::OnceLock<std::sync::Mutex<Probes>> = std::sync::OnceLock::new();
    let mut probed = PROBED
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let now = std::time::Instant::now();
    if let Some(&(worked, at)) = probed.get(bwrap) {
        if probe_stands(worked, at, now) {
            return worked;
        }
    }
    let worked = Command::new(bwrap)
        .args(sandbox_args(None, work))
        .arg("true")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    probed.insert(bwrap.to_path_buf(), (worked, now));
    worked
}

/// Files whose thumbnail failed because of the sandbox, not the file. They
/// are not tried again in this run and are never written to the cache.
fn session_failures() -> std::sync::MutexGuard<'static, std::collections::HashSet<String>> {
    static FAILED: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
        std::sync::OnceLock::new();
    FAILED
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut out = Vec::new();
        image::DynamicImage::ImageRgba8(image::RgbaImage::new(w, h))
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    }

    fn mtime(p: &Path) -> u64 {
        fs::metadata(p)
            .unwrap()
            .modified()
            .unwrap()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    fn cache_name(p: &Path) -> String {
        format!(
            "{:x}.png",
            md5::compute(crate::actions::file_uri(p).as_bytes())
        )
    }

    /// Writes a thumbnail for `p` into `dir` carrying `stamps`.
    fn put(dir: &Path, p: &Path, stamps: &[(&str, String)]) -> PathBuf {
        fs::create_dir_all(dir).unwrap();
        let s: Vec<(&str, &str)> = stamps.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let f = dir.join(cache_name(p));
        fs::write(&f, add_text_chunks(&png(4, 4), &s).unwrap()).unwrap();
        f
    }

    /// A `bwrap` that records its own arguments, one per line, in `bwrap.log`
    /// beside it and then runs the command after `--`.
    fn fake_bwrap(dir: &Path) {
        script(
            dir,
            "bwrap",
            "log=\"$(dirname \"$0\")/bwrap.log\"\n: > \"$log\"\n\
             while [ \"$1\" != \"--\" ]; do echo \"$1\" >> \"$log\"; shift; done\n\
             shift\nexec \"$@\"",
        );
    }

    fn setup() -> (tempfile::TempDir, Dirs) {
        let t = tempfile::tempdir().unwrap();
        fake_bwrap(&t.path().join("bin"));
        let dirs = Dirs {
            cache: t.path().join("cache"),
            thumbnailers: vec![t.path().join("tn")],
            path: vec![t.path().join("bin")],
        };
        (t, dirs)
    }

    #[test]
    fn cached_thumbnail_with_matching_mtime_is_used() {
        let (t, dirs) = setup();
        let f = t.path().join("a.txt");
        fs::write(&f, "x").unwrap();
        let cached = put(
            &dirs.cache.join("large"),
            &f,
            &[("Thumb::MTime", mtime(&f).to_string())],
        );
        assert_eq!(thumbnail(&dirs, &f), Some(cached));
    }

    #[test]
    fn cached_thumbnail_of_another_mtime_is_not_used() {
        let (t, dirs) = setup();
        let f = t.path().join("a.txt");
        fs::write(&f, "x").unwrap();
        put(
            &dirs.cache.join("large"),
            &f,
            &[("Thumb::MTime", (mtime(&f) + 1).to_string())],
        );
        assert_eq!(thumbnail(&dirs, &f), None);
    }

    #[test]
    fn exec_placeholders_are_substituted_and_words_stay_whole() {
        let t = parse_thumbnailer(
            "[Thumbnailer Entry]\nExec=prog -s %s 'in=%i' %o %u 100%% --uri=%u\nMimeType=a/b;\n",
        )
        .unwrap();
        let words = t.command(Path::new("/tmp/my file.stl"), Path::new("/c/out.png"), 256);
        assert_eq!(
            words,
            [
                "prog",
                "-s",
                "256",
                "in=/tmp/my file.stl",
                "/c/out.png",
                "file:///tmp/my%20file.stl",
                "100%",
                "--uri=file:///tmp/my%20file.stl",
            ]
            .map(OsString::from)
        );
    }

    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        fs::create_dir_all(dir).unwrap();
        let p = dir.join(name);
        fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    fn keyfile(dir: &Path, exec: &str, mime: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(
            dir.join("t.thumbnailer"),
            format!("[Thumbnailer Entry]\nExec={exec}\nMimeType={mime};\n"),
        )
        .unwrap();
    }

    #[test]
    fn thumbnailer_that_hangs_is_killed_with_everything_it_started() {
        let (t, dirs) = setup();
        let pidfile = t.path().join("pid");
        let sh = script(
            t.path(),
            "hang.sh",
            &format!("sleep 30 &\necho $! > {}\nwait", pidfile.display()),
        );
        let tn = Thumbnailer {
            try_exec: None,
            exec: sh.display().to_string(),
            mimes: vec![],
        };
        let out = t.path().join("o.png");
        let start = std::time::Instant::now();
        let run = run_thumbnailer(
            &tn,
            Path::new("/x"),
            &out,
            256,
            Duration::from_millis(300),
            &find_bwrap(&dirs.path).unwrap(),
        );
        assert_eq!(run, Run::TimedOut);
        assert!(start.elapsed() < Duration::from_secs(5));
        let pid = fs::read_to_string(&pidfile).unwrap();
        let gone = (0..50).any(|_| {
            // A killed child stays a zombie until its parent reaps it.
            let state = fs::read_to_string(format!("/proc/{}/stat", pid.trim())).ok();
            let dead = state.is_none_or(|s| s.contains(") Z "));
            if !dead {
                std::thread::sleep(Duration::from_millis(20));
            }
            dead
        });
        assert!(gone, "the grandchild is gone");
    }

    #[test]
    fn external_thumbnailers_run_inside_bubblewrap() {
        let (t, dirs) = setup();
        let plain = t.path().join("plain.png");
        fs::write(&plain, png(8, 8)).unwrap();
        let sh = script(t.path(), "mk.sh", "cp \"$1\" \"$2\"");
        keyfile(
            &dirs.thumbnailers[0],
            &format!("{} {} %o", sh.display(), plain.display()),
            "text/plain",
        );
        let f = t.path().join("a.txt");
        fs::write(&f, "hello").unwrap();
        thumbnail(&dirs, &f).unwrap();
        let log = fs::read_to_string(t.path().join("bin/bwrap.log")).unwrap();
        let args: Vec<&str> = log.lines().collect();
        for flag in [
            "--unshare-all",
            "--die-with-parent",
            "--new-session",
            "--clearenv",
        ] {
            assert!(args.contains(&flag), "{flag} missing in {args:?}");
        }
        let at = |flag: &str, path: &Path| {
            args.windows(3)
                .any(|w| w[0] == flag && w[1] == path.to_str().unwrap() && w[2] == w[1])
        };
        assert!(at("--ro-bind", &f), "the input is bound read-only");
        let writable: Vec<_> = args.windows(3).filter(|w| w[0] == "--bind").collect();
        assert_eq!(writable.len(), 1, "one writable folder");
        assert!(
            Path::new(writable[0][1]).starts_with(dirs.cache.join("large")),
            "and it is inside the thumbnail cache"
        );
        assert!(at("--ro-bind", Path::new("/usr")));
    }

    #[test]
    fn without_bwrap_no_external_thumbnailer_runs_but_images_still_decode() {
        let (t, mut dirs) = setup();
        dirs.path = vec![t.path().join("nowhere")];
        let marker = t.path().join("ran");
        let sh = script(t.path(), "mk.sh", &format!("touch {}", marker.display()));
        keyfile(
            &dirs.thumbnailers[0],
            &sh.display().to_string(),
            "text/plain",
        );
        let f = t.path().join("a.txt");
        fs::write(&f, "hello").unwrap();
        assert_eq!(thumbnail(&dirs, &f), None);
        assert!(!marker.exists(), "the thumbnailer did not run");
        let img = t.path().join("a.png");
        fs::write(&img, png(500, 500)).unwrap();
        assert!(thumbnail(&dirs, &img).is_some());
    }

    #[test]
    fn thumbnails_are_readable_by_their_owner_only() {
        let (t, dirs) = setup();
        let img = t.path().join("a.png");
        fs::write(&img, png(500, 500)).unwrap();
        let decoded = thumbnail(&dirs, &img).unwrap();
        let plain = t.path().join("plain.png");
        fs::write(&plain, png(8, 8)).unwrap();
        fs::set_permissions(&plain, fs::Permissions::from_mode(0o644)).unwrap();
        let sh = script(t.path(), "mk.sh", "cp \"$1\" \"$2\"");
        keyfile(
            &dirs.thumbnailers[0],
            &format!("{} {} %o", sh.display(), plain.display()),
            "text/plain",
        );
        let f = t.path().join("a.txt");
        fs::write(&f, "hello").unwrap();
        let external = thumbnail(&dirs, &f).unwrap();
        for p in [decoded, external] {
            let mode = fs::metadata(&p).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "{}", p.display());
        }
    }

    #[test]
    fn a_bwrap_that_cannot_start_runs_no_thumbnailer_and_records_nothing() {
        let (t, dirs) = setup();
        script(
            &t.path().join("bin"),
            "bwrap",
            "echo 'bwrap: No permissions to create new namespace' >&2\nexit 1",
        );
        let marker = t.path().join("ran");
        let sh = script(t.path(), "mk.sh", &format!("touch {}", marker.display()));
        keyfile(
            &dirs.thumbnailers[0],
            &sh.display().to_string(),
            "text/plain",
        );
        let f = t.path().join("a.txt");
        fs::write(&f, "hello").unwrap();
        assert_eq!(thumbnail(&dirs, &f), None);
        assert!(!marker.exists());
        assert!(!has_failed(&dirs.cache, &cache_name(&f), mtime(&f)));
        assert!(
            !dirs.cache.join("fail").exists(),
            "no failure folder either"
        );
    }
}
