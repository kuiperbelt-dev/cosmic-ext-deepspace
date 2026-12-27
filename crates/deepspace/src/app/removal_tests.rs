//! Removals run for real in a made-up folder.

use super::kept::tests::{app, pick, scan};
use super::{App, Message};
use cosmic::Application;
use scanner::{Removal, SizeMode, ROOT};
use std::fs;
use std::os::unix::fs::PermissionsExt;

/// Does the removals the review asks for, as the worker does.
pub(super) fn remove(app: &mut App) {
    let review = app.review.as_ref().unwrap();
    let targets: Vec<_> = review.acting(review.how).map(|i| i.target.clone()).collect();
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
    assert_eq!(review.kept_text(), Some("The rest was kept"));
    assert!(before - size(&app) >= 20_000, "the two files left the total");
    let tree = app.walk.as_ref().unwrap().tree();
    assert_eq!(tree.find(&big.join("open/0")), None);
    assert!(tree.find(&big.join("locked/0")).is_some());
}
