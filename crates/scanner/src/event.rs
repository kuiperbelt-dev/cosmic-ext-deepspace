use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Dir,
    File,
    Symlink,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub path: PathBuf,
    pub size: u64,
    pub kind: NodeKind,
    /// Recursive descendant count, excluding the node itself. 0 for files
    /// and symlinks.
    pub entries: u64,
    pub mtime: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub entries_seen: u64,
    pub bytes_seen: u64,
    pub current_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Done {
    pub total: u64,
    pub entries: u64,
    pub elapsed_secs: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanError {
    pub path: PathBuf,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ScanEvent {
    Node(Node),
    Progress(Progress),
    Done(Done),
    Error(ScanError),
}

/// Serialize one event as a JSON line. Wire limitation: non-UTF-8 paths
/// serialize lossily (serde_json's PathBuf handling uses `to_string_lossy`)
/// and therefore do not read back as they were.
pub fn event_to_line(ev: &ScanEvent) -> String {
    let mut s = serde_json::to_string(ev).expect("ScanEvent is always serializable");
    s.push('\n');
    s
}

/// The line `dspace-scan --tree --progress` writes to stderr while it walks.
pub fn progress_line(entries: u64) -> String {
    format!("progress {entries}\n")
}

/// The entry count of a [`progress_line`], `None` for any other line.
pub fn parse_progress_line(line: &str) -> Option<u64> {
    line.trim_end().strip_prefix("progress ")?.parse().ok()
}
