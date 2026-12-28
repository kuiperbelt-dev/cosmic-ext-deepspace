//! Choices that are kept between runs, next to the recent folders.

use crate::lists::AgeSel;
use crate::recents::state_dir;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

const PREFS_FILE: &str = "prefs.json";

/// How the Overview draws the folder in view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChartKind {
    #[default]
    Sunburst,
    Treemap,
}

/// Version of the file layout and of the defaults it was saved against.
/// Files from before versions existed read as 0.
pub const VERSION: u32 = 1;

/// One list page's filter as saved: the type by name, so a renamed or removed
/// type reads as "any".
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFilter {
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub min_size: u64,
    #[serde(default)]
    pub age: AgeSel,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFilters {
    #[serde(default)]
    pub largest: SavedFilter,
    #[serde(default)]
    pub old: SavedFilter,
    #[serde(default)]
    pub search: SavedFilter,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prefs {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub chart: ChartKind,
    #[serde(default)]
    pub filters: SavedFilters,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            version: VERSION,
            chart: ChartKind::default(),
            filters: SavedFilters::default(),
        }
    }
}

fn path() -> PathBuf {
    state_dir().join(PREFS_FILE)
}

/// The saved choices; the defaults when nothing readable is saved.
pub fn load() -> Prefs {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|text| serde_json::from_str::<Prefs>(&text).ok())
        .unwrap_or_default()
}

static NEXT_SEQ: AtomicU64 = AtomicU64::new(1);
/// The newest sequence number written, held while writing so saves never
/// interleave.
static WRITTEN: Mutex<u64> = Mutex::new(0);

/// Numbers a save in the order the choice was made.
pub fn next_seq() -> u64 {
    NEXT_SEQ.fetch_add(1, Ordering::SeqCst)
}

/// Writes `prefs` unless a later choice (a higher `seq`) is already on disk,
/// so saves that run out of order leave the last choice in the file.
pub fn save(prefs: &Prefs, seq: u64) -> std::io::Result<()> {
    let mut written = WRITTEN.lock().unwrap_or_else(|e| e.into_inner());
    if seq < *written {
        return Ok(());
    }
    let path = path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let bytes = serde_json::to_vec(&Prefs {
        version: VERSION,
        ..prefs.clone()
    })
    .expect("prefs are always serializable");
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, &path)?;
    *written = seq;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recents::test_env::{lock_env, EnvRestore};

    fn with_state_dir(f: impl FnOnce(&std::path::Path)) {
        let _env = lock_env();
        let _restore = EnvRestore::snapshot(&["DEEPSPACE_STATE_DIR"]);
        let tmp = tempfile::tempdir().unwrap();
        std::env::set_var("DEEPSPACE_STATE_DIR", tmp.path().join("new"));
        f(tmp.path());
    }

    fn chart(kind: ChartKind) -> Prefs {
        Prefs {
            chart: kind,
            ..Default::default()
        }
    }

    #[test]
    fn the_choice_survives_a_restart() {
        with_state_dir(|_| {
            assert_eq!(load().chart, ChartKind::Sunburst, "nothing saved yet");
            save(&chart(ChartKind::Treemap), next_seq()).unwrap();
            assert_eq!(load().chart, ChartKind::Treemap);
            save(&chart(ChartKind::Sunburst), next_seq()).unwrap();
            assert_eq!(load().chart, ChartKind::Sunburst);
        });
    }

    #[test]
    fn a_file_from_before_filters_and_versions_still_loads() {
        with_state_dir(|_| {
            let dir = state_dir();
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(PREFS_FILE), r#"{"chart":"treemap"}"#).unwrap();
            let p = load();
            assert_eq!(p.chart, ChartKind::Treemap);
            assert_eq!(p.version, 0, "an old file reads as version 0");
            assert_eq!(p.filters, SavedFilters::default());
            save(&p, next_seq()).unwrap();
            assert_eq!(load().version, VERSION);
        });
    }
}
