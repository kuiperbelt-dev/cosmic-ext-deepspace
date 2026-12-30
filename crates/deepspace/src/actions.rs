//! Context-action helpers: $PATH lookup, file URI encoding, terminal
//! resolution, and the file-manager/default-app/clipboard actions wired
//! in `app::Deepspace::update`.

use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Locate `name` on `PATH`, returning the first candidate that is a
/// regular file with any execute bit set.
pub fn which(name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(|dir| dir.join(name))
        .find(|p| is_executable_file(p))
}

fn is_executable_file(p: &Path) -> bool {
    let Ok(md) = std::fs::metadata(p) else {
        return false;
    };
    md.is_file() && md.permissions().mode() & 0o111 != 0
}

/// `file://` URI for `path`: UTF-8 percent-encoding of every byte not in
/// the RFC 3986 unreserved set (`ALPHA / DIGIT / "-" / "." / "_" / "~"`),
/// with `/` kept literal.
pub fn file_uri(path: &Path) -> String {
    fn unreserved(b: u8) -> bool {
        matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/')
    }
    let mut uri = String::from("file://");
    for &b in path.as_os_str().as_bytes() {
        if unreserved(b) {
            uri.push(char::from(b));
        } else {
            uri.push_str(&format!("%{b:02X}"));
        }
    }
    uri
}

/// `text/uri-list` payload for `paths`: one `file://` URI per line,
/// newline-separated with a trailing newline (the text/uri-list
/// convention). Relative inputs are absolute-ized against the current
/// working directory; raw non-UTF-8 path bytes are percent-encoded
/// as-is (no lossy conversion needed — `file_uri` works on bytes).
pub fn format_uri_list(paths: &[PathBuf]) -> String {
    uri_list(std::env::current_dir().ok().as_deref(), paths)
}

fn uri_list(cwd: Option<&Path>, paths: &[PathBuf]) -> String {
    let mut out = String::new();
    for p in paths {
        let joined;
        let abs: &Path = if p.is_absolute() {
            p
        } else {
            joined = cwd.map(|c| c.join(p));
            joined.as_deref().unwrap_or(p)
        };
        out.push_str(&file_uri(abs));
        out.push('\n');
    }
    out
}

/// Resolve a terminal emulator for `dir` and build the launch `Command`.
/// Order: `xdg-terminal-exec` → `$TERMINAL` → `cosmic-term`, `gnome-terminal`,
/// `konsole`, `kgx`, `kitty`, `alacritty`, `wezterm`, `foot`. The working
/// directory is passed as an argument (never `Command::current_dir`):
/// `--working-directory DIR` by default, `--working-directory=DIR` joined
/// for `gnome-terminal`, `--workdir DIR` for `konsole`.
pub fn terminal_command(dir: &Path) -> Option<Command> {
    if let Some(bin) = which("xdg-terminal-exec") {
        return Some(terminal_cmd("xdg-terminal-exec", bin, dir));
    }
    if let Some(bin) = resolve_terminal_env() {
        // Flag style follows the $TERMINAL value's file stem, so
        // `TERMINAL=gnome-terminal` gets the joined flag even though the
        // name came from the environment rather than the built-in list.
        let stem = bin.file_stem()?.to_string_lossy().into_owned();
        return Some(terminal_cmd(&stem, bin, dir));
    }
    for name in [
        "cosmic-term",
        "gnome-terminal",
        "konsole",
        "kgx",
        "kitty",
        "alacritty",
        "wezterm",
        "foot",
    ] {
        if let Some(bin) = which(name) {
            return Some(terminal_cmd(name, bin, dir));
        }
    }
    None
}

/// The `$TERMINAL` override, if set and resolvable: a value with a path
/// separator must itself be an executable file; a bare name is looked up
/// on `PATH`.
fn resolve_terminal_env() -> Option<PathBuf> {
    let term = std::env::var("TERMINAL").ok()?;
    if term.is_empty() {
        return None;
    }
    if term.contains('/') {
        let p = PathBuf::from(&term);
        is_executable_file(&p).then_some(p)
    } else {
        which(&term)
    }
}

fn terminal_cmd(stem: &str, bin: PathBuf, dir: &Path) -> Command {
    let mut cmd = Command::new(bin);
    match stem {
        "gnome-terminal" => {
            cmd.arg(format!("--working-directory={}", dir.display()));
        }
        "konsole" => {
            cmd.arg("--workdir").arg(dir);
        }
        _ => {
            cmd.arg("--working-directory").arg(dir);
        }
    }
    cmd
}

/// Ask the freedesktop FileManager1 service to show (and highlight)
/// `path` via `ShowItems`; on any failure (no service, no method, no
/// session bus) fall back to `xdg-open` on the parent directory.
pub async fn reveal_in_file_manager(path: &Path) {
    if show_items(path).await.is_err() {
        cosmic_ext_log::debug!(
            "reveal-fallback",
            "FileManager1 ShowItems failed; opening the folder with xdg-open"
        );
        let target = path.parent().unwrap_or(path);
        if let Err(e) = Command::new("xdg-open")
            .arg(target)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            cosmic_ext_log::error!(
                "open-folder-failed",
                "The folder could not be opened: {}",
                e.kind()
            );
        }
    }
}

async fn show_items(path: &Path) -> zbus::Result<()> {
    let conn = zbus::Connection::session().await?;
    let proxy = zbus::Proxy::new(
        &conn,
        "org.freedesktop.FileManager1",
        "/org/freedesktop/FileManager1",
        "org.freedesktop.FileManager1",
    )
    .await?;
    proxy
        .call_method("ShowItems", &(vec![file_uri(path)], ""))
        .await?;
    Ok(())
}

/// Open `path` with the default application via `xdg-open`, discarding
/// its output.
pub fn open_with_default(path: &Path) -> io::Result<()> {
    Command::new("xdg-open")
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uri_list_percent_encodes_and_trails_one_newline() {
        assert_eq!(
            uri_list(Some(Path::new("/t")), &[PathBuf::from("/t/a b.txt")]),
            "file:///t/a%20b.txt\n"
        );
    }
}
