//! Removals run for real in a made-up folder.

use super::kept::tests::{app, pick, scan};
use super::{after, App, Message};
use crate::keys::Shortcut;
use crate::review::Stage;
use cosmic::Application;
use scanner::{Removal, SizeMode, ROOT};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Does the removals the review asks for, as the worker does.
pub(super) fn remove(app: &mut App) {
    let review = app.review.as_ref().unwrap();
    let targets: Vec<_> = review
        .acting(review.how)
        .map(|i| i.target.clone())
        .collect();
    for target in targets {
        let how = app.review.as_ref().unwrap().how;
        let done = scanner::remove_watched(&target, how, &app.home, &app.watch);
        let _ = app.update(Message::Removed(target.path.clone(), done));
    }
}

#[test]
fn what_is_left_of_a_half_deleted_folder_is_what_the_app_counts() {
    let (dir, mut app) = app();
    let big = dir.path().join("big");
    for (folder, files) in [("open", 2), ("locked", 1)] {
        fs::create_dir_all(big.join(folder)).unwrap();
        for n in 0..files {
            fs::write(big.join(folder).join(n.to_string()), vec![1; 10_000]).unwrap();
        }
    }
    let lock = |mode| {
        fs::set_permissions(big.join("locked"), fs::Permissions::from_mode(mode)).unwrap();
    };
    lock(0o500);
    scan(&mut app, Message::Scan(dir.path().into()));
    let size = |app: &App| {
        let tree = app.walk.as_ref().unwrap().tree();
        tree.size(ROOT, SizeMode::Apparent)
    };
    let before = size(&app);
    pick(&mut app, &big);
    let _ = app.update(Message::Review);
    let _ = app.update(Message::ReviewGo(Removal::Permanent));
    let _ = app.update(Message::ReviewConfirm);
    remove(&mut app);
    lock(0o700);

    let review = app.review.as_ref().unwrap();
    let said = review.removed_text().unwrap();
    assert!(said.starts_with("2 files deleted, "), "{said}");
    assert!(said.ends_with(" freed"), "{said}");
    assert_eq!(review.kept_text().as_deref(), Some("The rest was kept"));
    assert!(
        before - size(&app) >= 20_000,
        "the two files left the total"
    );
    let tree = app.walk.as_ref().unwrap().tree();
    assert_eq!(tree.find(&big.join("open/0")), None);
    assert!(tree.find(&big.join("locked/0")).is_some());
}

/// Hands the app the count its task would bring.
fn count(app: &mut App) {
    let review = app.review.as_ref().unwrap();
    assert_eq!(review.stage, Stage::Counting);
    let trashes: Vec<_> = review.chosen().map(|i| i.target.clone()).collect();
    let _ = app.update(Message::TrashCounted(
        app.count_number,
        after::count(&trashes),
    ));
}

/// A Trash of this disk in `root`, holding `names`.
fn trash(root: &Path, names: &[&str]) -> PathBuf {
    // SAFETY: no preconditions.
    let trash = root.join(format!(".Trash-{}", unsafe { libc::getuid() }));
    fs::create_dir_all(trash.join("files")).unwrap();
    fs::create_dir_all(trash.join("info")).unwrap();
    for name in names {
        fs::write(trash.join("files").join(name), "x").unwrap();
    }
    trash
}

fn empty(app: &mut App, trash: &Path) {
    let id = app.walk.as_ref().unwrap().tree().find(trash).unwrap();
    let _ = app.update(Message::EmptyTrash(vec![id]));
}

#[test]
fn emptying_the_trash_asks_about_what_is_in_it_now_and_deletes_only_that() {
    let (dir, mut app) = app();
    let trash = trash(dir.path(), &["a"]);
    scan(&mut app, Message::Scan(dir.path().into()));
    // Thrown away after the scan, before the button.
    fs::write(trash.join("files/b"), vec![1; 100_000]).unwrap();
    empty(&mut app, &trash);
    count(&mut app);
    let review = app.review.as_ref().unwrap();
    assert_eq!(review.asked_items(), 2);
    assert!(review.chosen_size() >= 100_000, "{}", review.chosen_size());
    // Thrown away while the question is open.
    fs::write(trash.join("files/late"), "late").unwrap();
    let _ = app.update(Message::ReviewConfirm);
    remove(&mut app);
    assert!(trash.join("files/late").exists());
    assert!(!trash.join("files/a").exists() && !trash.join("files/b").exists());
    let review = app.review.as_ref().expect("the dialog stays to say so");
    let said = review.removed_text().unwrap();
    assert!(
        said.starts_with("2 items deleted from the Trash, "),
        "{said}"
    );
    assert_eq!(review.kept_text().as_deref(), Some("1 new item was kept"));
}

#[test]
fn a_trash_is_only_said_to_be_emptied_when_it_is() {
    let (dir, mut app) = app();
    let trash = trash(dir.path(), &["a"]);
    scan(&mut app, Message::Scan(dir.path().into()));
    empty(&mut app, &trash);
    count(&mut app);
    let _ = app.update(Message::ReviewConfirm);
    let mut all = app.review.clone().unwrap();
    remove(&mut app);
    assert!(app.review.is_none(), "nothing to stay for");
    // The same with a second Trash that was not reached.
    let mut two = all.items[0].clone();
    two.id += 1;
    two.target.path = "/nowhere/demo/.Trash-1".into();
    all.items.push(two);
    let first = all.take_next().unwrap();
    all.stopping = true;
    all.finished(&first.path, Ok(Default::default()));
    assert_eq!(all.take_next(), None);
    assert!(!all.quiet());
    assert_ne!(all.removed_text().as_deref(), Some("Trash emptied"));
    let alone: Vec<_> = all.left_alone().map(|(_, why)| why).collect();
    assert_eq!(alone, ["Stopped before it was emptied"]);
}

#[test]
fn a_trash_with_a_link_for_its_files_is_left_whole() {
    let (dir, mut app) = app();
    let trash = trash(dir.path(), &[]);
    fs::remove_dir(trash.join("files")).unwrap();
    fs::create_dir(dir.path().join("elsewhere")).unwrap();
    fs::write(dir.path().join("elsewhere/a"), "a").unwrap();
    std::os::unix::fs::symlink(dir.path().join("elsewhere"), trash.join("files")).unwrap();
    fs::write(trash.join("info/a.trashinfo"), "x").unwrap();
    scan(&mut app, Message::Scan(dir.path().into()));
    empty(&mut app, &trash);
    count(&mut app);
    assert!(app.review.is_none());
    assert_eq!(
        app.note.as_deref(),
        Some("Trash: its files folder is a link, so nothing was deleted.")
    );
    assert!(trash.join("info/a.trashinfo").exists());
}

#[test]
fn the_keys_select_nothing_in_the_trash_group() {
    let (dir, mut app) = app();
    trash(dir.path(), &["a", "b"]);
    scan(&mut app, Message::Scan(dir.path().into()));
    let dirs = scanner::CleanupDirs::from_env(&app.home);
    let lists = {
        let tree = app.walk.as_ref().unwrap().tree();
        crate::lists::build(&tree, app.browse.mode, &dirs, 0, &app.filters)
    };
    assert_eq!(lists.cleanup[0].kind, scanner::CleanupKind::Trash);
    app.lists = Some(lists);
    app.page = crate::app::Page::Cleanup;
    let _ = app.update(Message::Key(Shortcut::Next));
    let _ = app.update(Message::Key(Shortcut::Mark));
    assert!(app.browse.selected.is_none() && app.marks.is_empty());
}

#[test]
fn clear_during_a_new_scan_clears_what_waits_for_it_too() {
    let (dir, mut app) = app();
    fs::write(dir.path().join("f"), "x").unwrap();
    scan(&mut app, Message::Scan(dir.path().into()));
    pick(&mut app, &dir.path().join("f"));
    let _ = app.update(Message::Review);
    let review = app.review.take().unwrap();
    assert!(
        review.items[0].target.file.is_some(),
        "compared before it goes"
    );
    let _ = app.update(Message::Rescan);
    let _ = app.update(Message::ClearMarks);
    scan(&mut app, Message::Tick);
    assert!(app.marks.is_empty());
}
