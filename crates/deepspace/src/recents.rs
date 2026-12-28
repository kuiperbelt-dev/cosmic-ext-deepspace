use std::path::{Path, PathBuf};

const RECENTS_CAP: usize = 8;
const RECENTS_FILE: &str = "recents.json";

pub fn state_path() -> PathBuf {
    state_dir().join(RECENTS_FILE)
}

/// Where the app keeps what it remembers between runs.
pub fn state_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("DEEPSPACE_STATE_DIR").filter(|s| !s.is_empty()) {
        return PathBuf::from(dir);
    }
    state_home().join("deepspace")
}

fn state_home() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_STATE_HOME").filter(|s| !s.is_empty()) {
        return PathBuf::from(xdg);
    }
    match std::env::var_os("HOME").filter(|s| !s.is_empty()) {
        Some(home) => PathBuf::from(home).join(".local").join("state"),
        None => PathBuf::from(".local").join("state"),
    }
}

pub fn load() -> Vec<PathBuf> {
    match std::fs::read_to_string(state_path()) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

pub fn save(list: &[PathBuf]) -> std::io::Result<()> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let bytes = serde_json::to_vec(list).expect("path list is always serializable");
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, &path)
}

pub fn push_recent(list: &mut Vec<PathBuf>, p: &Path) {
    list.retain(|e| e != p);
    list.insert(0, p.to_path_buf());
    list.truncate(RECENTS_CAP);
}

#[cfg(test)]
pub(crate) mod test_env {
    use std::sync::{Mutex, MutexGuard};

    /// Single lock shared by every test that touches process env vars
    /// (recents + app screen tests): cargo runs test threads in parallel.
    pub(crate) static ENV_LOCK: Mutex<()> = Mutex::new(());

    pub(crate) fn lock_env() -> MutexGuard<'static, ()> {
        ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) struct EnvRestore {
        saved: Vec<(&'static str, Option<std::ffi::OsString>)>,
    }

    impl EnvRestore {
        pub(crate) fn snapshot(keys: &[&'static str]) -> Self {
            EnvRestore {
                saved: keys.iter().map(|k| (*k, std::env::var_os(k))).collect(),
            }
        }
    }

    impl Drop for EnvRestore {
        fn drop(&mut self) {
            for (key, val) in &self.saved {
                match val {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_env::{lock_env, EnvRestore};
    use super::*;

    #[test]
    fn save_load_roundtrips_through_env_override() {
        let _env = lock_env();
        let _restore = EnvRestore::snapshot(&["DEEPSPACE_STATE_DIR"]);
        let tmp = tempfile::tempdir().unwrap();
        std::env::set_var("DEEPSPACE_STATE_DIR", tmp.path());
        let list = vec![
            std::path::PathBuf::from("/a"),
            std::path::PathBuf::from("/b/c"),
        ];
        save(&list).unwrap();
        assert_eq!(state_path(), tmp.path().join("recents.json"));
        assert_eq!(load(), list);
    }
}
