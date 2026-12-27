//! The selection across a new scan. Each pick is remembered as it was seen:
//! the item, its size and date, and for a folder what was in it. Whatever no
//! longer matches is dropped from the selection.

use super::{current_target, App};
use crate::dupes::{GroupGuard, Guard, Guards};
use scanner::{NodeId, NodeKind, SizeMode, Target, Tree};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(super) struct Kept {
    target: Target,
    /// For a folder: [`inside`] of it.
    inside: Option<u64>,
    /// The duplicate groups of what was picked, so one copy still stays.
    copies: Vec<(PathBuf, Arc<GroupGuard>)>,
}

/// A number that changes when something in the folder `id` is added, removed,
/// renamed or gets another date, or when the sizes no longer add up the same.
/// The same items give the same number in any order.
fn inside(tree: &Tree, id: NodeId) -> u64 {
    let hash = |value: &dyn Fn(&mut DefaultHasher)| {
        let mut h = DefaultHasher::new();
        value(&mut h);
        h.finish()
    };
    let mut sum = 0u64;
    let mut folders = vec![(id, 0u64)];
    while let Some((folder, above)) = folders.pop() {
        for child in tree.children(folder) {
            let one = hash(&|h| {
                above.hash(h);
                tree.name(child).as_bytes().hash(h);
                (tree.kind(child) as u8).hash(h);
                tree.mtime(child).hash(h);
                tree.is_unreadable(child).hash(h);
            });
            sum = sum.wrapping_add(one);
            folders.push((child, one));
        }
    }
    // Sizes are summed, not taken one by one: which of a file's hard links
    // counts its size differs from scan to scan.
    hash(&|h| (sum, tree.mtime(id), tree.size(id, SizeMode::Apparent)).hash(h))
}

impl App {
    /// The duplicate groups the check before deleting goes by: those carried
    /// over from before the scan, and those of the search on screen.
    pub(super) fn guard_groups(&self) -> Guards {
        if self.carried.is_empty() {
            return self.dupes.guards.clone();
        }
        let mut groups = self.carried.clone();
        let now = self.dupes.guards.iter();
        groups.extend(now.map(|(p, g)| (p.clone(), g.clone())));
        Arc::new(groups)
    }

    /// The user's marked items that a scan of `root` will read, as they are
    /// now, waiting ones included.
    pub(super) fn kept(&mut self, root: &Path) -> Vec<Kept> {
        let waiting = std::mem::take(&mut self.marks_to_keep);
        let Some(walk) = &self.walk else {
            return Vec::new();
        };
        let tree = walk.tree();
        let groups = self.guard_groups();
        let mut kept: Vec<Kept> = self
            .dupes
            .own_marks(&self.marks)
            .filter_map(|id| {
                let target = self.targets.get(&id)?.clone();
                let copies = groups
                    .iter()
                    .filter(|(p, _)| p.starts_with(&target.path))
                    .map(|(p, g)| (p.clone(), g.clone()))
                    .collect();
                let inside = (target.kind == NodeKind::Dir).then(|| inside(&tree, id));
                Some(Kept {
                    target,
                    inside,
                    copies,
                })
            })
            .collect();
        let new: HashSet<PathBuf> = kept.iter().map(|k| k.target.path.clone()).collect();
        kept.extend(
            waiting
                .into_iter()
                .filter(|k| !new.contains(&k.target.path)),
        );
        kept.retain(|k| k.target.path.starts_with(root));
        kept
    }

    /// Marks again what was marked before this scan and is still the same,
    /// and says what is not.
    pub(super) fn keep_marks(&mut self) {
        let Some(walk) = self.walk.clone() else {
            return;
        };
        let mut same = Vec::new();
        let mut changed = Vec::new();
        {
            let tree = walk.tree();
            for kept in std::mem::take(&mut self.marks_to_keep) {
                let found = tree.find(&kept.target.path);
                // Picked again while the scan ran: that pick counts.
                if found.is_some_and(|id| self.marks.has(id)) {
                    continue;
                }
                let found = found.filter(|&id| {
                    let now = current_target(&kept.target.path, tree.kind(id), tree.mtime(id));
                    now.is_ok_and(|now| now == kept.target)
                        && kept.inside.is_none_or(|seen| seen == inside(&tree, id))
                });
                match found {
                    Some(id) => same.push((id, kept)),
                    None => changed.push(kept.target.path),
                }
            }
        }
        let groups: Guards = Arc::new(
            same.iter()
                .flat_map(|(_, k)| k.copies.iter().cloned())
                .collect(),
        );
        let removing = same.iter().map(|(_, k)| k.target.path.clone()).collect();
        let guard = Guard::new(groups.clone(), removing);
        let mut alone = Vec::new();
        for (id, kept) in same {
            if guard.refusal(&kept.target.path).is_some() {
                alone.push(kept.target.path);
            } else {
                self.mark(id);
            }
        }
        self.carried = Arc::unwrap_or_clone(groups);
        if let Some(line) = dropped_line(&changed, &alone) {
            self.note = Some(line);
        }
    }
}

/// What to say about picks that did not come through a new scan.
fn dropped_line(changed: &[PathBuf], alone: &[PathBuf]) -> Option<String> {
    let name = |p: &PathBuf| {
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    match (changed, alone) {
        ([], []) => None,
        ([one], []) => Some(format!("{} changed and is no longer selected.", name(one))),
        ([], [one]) => Some(format!(
            "No other copy of {} is left, so it is no longer selected.",
            name(one)
        )),
        _ => Some(format!(
            "{} changed and are no longer selected.",
            crate::view::items((changed.len() + alone.len()) as u64)
        )),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use crate::app::{App, Flags, Message};
    use cosmic::app::Core;
    use cosmic::Application;
    use std::path::Path;
    use std::time::Duration;

    pub(crate) fn app() -> (tempfile::TempDir, App) {
        let dir = tempfile::tempdir().unwrap();
        let app = App::init(Core::default(), Flags { path: None }).0;
        (dir, app)
    }

    /// Sends `message` and waits for the scan it started.
    pub(crate) fn scan(app: &mut App, message: Message) {
        let _ = app.update(message);
        while app.scanning() {
            std::thread::sleep(Duration::from_millis(160));
            let _ = app.update(Message::Tick);
        }
    }

    pub(crate) fn pick(app: &mut App, path: &Path) {
        let id = app.walk.as_ref().unwrap().tree().find(path).unwrap();
        let _ = app.update(Message::Mark(id));
    }

    fn marked(app: &App) -> Vec<String> {
        let tree = app.walk.as_ref().unwrap().tree();
        let ids = app.marks.ids().iter();
        let mut names: Vec<_> = ids
            .map(|&id| tree.name(id).to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// Dates move in whole seconds, and every file here was just made.
    fn age(path: &Path) {
        let old = std::time::SystemTime::now() - Duration::from_secs(1000);
        let file = std::fs::File::open(path).unwrap();
        file.set_modified(old).unwrap();
    }

    #[test]
    fn a_file_that_changed_is_no_longer_selected_after_a_new_scan() {
        let (dir, mut app) = app();
        for name in ["report", "notes", "same"] {
            std::fs::write(dir.path().join(name), "old").unwrap();
            age(&dir.path().join(name));
        }
        scan(&mut app, Message::Scan(dir.path().into()));
        for name in ["report", "notes", "same"] {
            pick(&mut app, &dir.path().join(name));
        }
        // Another file under the same name, and one edited in place.
        std::fs::write(dir.path().join("tmp"), "new").unwrap();
        age(&dir.path().join("tmp"));
        std::fs::rename(dir.path().join("tmp"), dir.path().join("report")).unwrap();
        std::fs::write(dir.path().join("notes"), "longer now").unwrap();
        age(&dir.path().join("notes"));
        scan(&mut app, Message::Rescan);
        assert_eq!(marked(&app), ["same"]);
        assert_eq!(
            app.note.as_deref(),
            Some("2 items changed and are no longer selected.")
        );
    }

    #[test]
    fn a_folder_with_something_new_or_changed_in_it_is_no_longer_selected() {
        let (dir, mut app) = app();
        let folders = ["added", "edited", "renamed", "same"];
        for name in folders {
            let inside = dir.path().join(name).join("sub");
            std::fs::create_dir_all(&inside).unwrap();
            std::fs::write(inside.join("a"), "a").unwrap();
            for p in [inside.join("a"), inside.clone(), dir.path().join(name)] {
                age(&p);
            }
        }
        scan(&mut app, Message::Scan(dir.path().into()));
        for name in folders {
            pick(&mut app, &dir.path().join(name));
        }
        std::fs::write(dir.path().join("added/sub/thesis"), "new").unwrap();
        std::fs::write(dir.path().join("edited/sub/a"), "more work").unwrap();
        // Keeps every size, count and file date.
        std::fs::rename(
            dir.path().join("renamed/sub/a"),
            dir.path().join("renamed/sub/b"),
        )
        .unwrap();
        age(&dir.path().join("renamed/sub"));
        scan(&mut app, Message::Rescan);
        assert_eq!(marked(&app), ["same"]);
        // And it is still the same after one more.
        scan(&mut app, Message::Rescan);
        assert_eq!(marked(&app), ["same"]);
    }

    #[test]
    fn a_copy_picked_by_hand_stays_only_while_another_copy_does() {
        for gone_before_the_scan in [true, false] {
            let (dir, mut app) = app();
            let (kept, other) = (dir.path().join("f"), dir.path().join("g"));
            std::fs::write(&kept, "same").unwrap();
            std::fs::write(&other, "same").unwrap();
            scan(&mut app, Message::Scan(dir.path().into()));
            search(&mut app, dir.path());
            pick(&mut app, &kept);
            if gone_before_the_scan {
                std::fs::remove_file(&other).unwrap();
            }
            scan(&mut app, Message::Rescan);
            if gone_before_the_scan {
                assert!(marked(&app).is_empty());
                assert_eq!(
                    app.note.as_deref(),
                    Some("No other copy of f is left, so it is no longer selected.")
                );
            } else {
                assert_eq!(marked(&app), ["f"]);
                std::fs::remove_file(&other).unwrap();
                let _ = app.update(Message::Review);
                let why = app.removal_guard().refusal(&kept);
                assert!(why.is_some(), "the check before deleting still knows");
            }
        }
    }

    fn search(app: &mut App, root: &Path) {
        let walk = app.walk.clone().unwrap();
        let ready = {
            let tree = walk.tree();
            let files = scanner::dupes::candidates(&tree, 1, root);
            let search = scanner::Dupes::start(files);
            while !search.progress().done {
                std::thread::sleep(Duration::from_millis(5));
            }
            let mut ready = crate::dupes::ready(&tree, search.take_found().unwrap(), 1);
            ready.targets.clear();
            ready
        };
        let generation = app.dupes.generation;
        let _ = app.update(Message::DupesReady(generation, ready));
    }
}
