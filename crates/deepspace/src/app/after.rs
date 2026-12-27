//! What follows a removal: the toast with Undo, putting things back, and the
//! keys the review dialog answers.

use super::{clock, App, Message};
use crate::keys::Shortcut;
use crate::leave::Unfinished;
use crate::review::{Answer, Review, Stage};
use cosmic::app::Task;
use cosmic::widget::toaster::{self, Toast, Toasts};
use scanner::{NodeId, Removal, Target, TrashContent};
use std::path::PathBuf;
use std::time::Duration;

/// A move to the Trash that can be taken back.
pub(super) struct Undo {
    number: u64,
    scan_id: u64,
    items: Vec<(NodeId, Target)>,
}

impl Undo {
    pub(super) fn number(&self) -> u64 {
        self.number
    }
}

/// What each Trash folder held, by path, or why it can't be emptied.
pub type Counts = Vec<(PathBuf, Result<TrashContent, &'static str>)>;

/// Reads the Trash folders: run it off the UI thread.
pub(super) fn count(trashes: &[Target]) -> Counts {
    trashes
        .iter()
        .map(|t| (t.path.clone(), scanner::trash_content(t)))
        .collect()
}

/// A dialog's buttons can take the keyboard once they have been drawn.
const DIALOG_DRAWN: Duration = Duration::from_millis(60);

fn focus_dialog() -> Task<Message> {
    Task::future(async {
        tokio::time::sleep(DIALOG_DRAWN).await;
        cosmic::Action::App(Message::FocusDialog)
    })
}

impl App {
    /// Runs `change`, and when it brought up another step of the review puts
    /// the keyboard on that step's button.
    pub(super) fn stepping(
        &mut self,
        change: impl FnOnce(&mut Self) -> Task<Message>,
    ) -> Task<Message> {
        let step = |app: &App| {
            app.review
                .as_ref()
                .map(|r| std::mem::discriminant(&r.stage))
        };
        let before = step(self);
        let task = change(self);
        match step(self).is_some_and(|now| Some(now) != before) {
            true => Task::batch([task, focus_dialog()]),
            false => task,
        }
    }

    /// Where the review is about to ask about a Trash, reads it first.
    pub(super) fn count_trash(&mut self) -> Task<Message> {
        let trashes = self.review.as_mut().map(Review::count).unwrap_or_default();
        if trashes.is_empty() {
            return Task::none();
        }
        self.count_number += 1;
        let number = self.count_number;
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || count(&trashes))
                    .await
                    .unwrap_or_default()
            },
            move |c| cosmic::Action::App(Message::TrashCounted(number, c)),
        )
    }

    pub(super) fn trash_counted(&mut self, number: u64, counts: Counts) {
        let Some(review) = self.review.as_mut().filter(|_| number == self.count_number) else {
            return;
        };
        review.counted(counts);
        // Emptying has no list to go back to.
        if review.emptying && review.stage == Stage::Choose {
            let why = review.items.iter().find_map(|i| i.refused);
            self.note = why.map(|why| format!("Trash: {why}."));
            self.review = None;
        }
    }

    /// Escape on the review: back one step, or closed.
    pub(super) fn escape_review(&mut self) -> Task<Message> {
        match self.review.as_ref().and_then(Review::escape) {
            Some(answer) => self.answer(answer),
            None => Task::none(),
        }
    }

    /// Closes the review and tells what it did.
    pub(super) fn close_review(&mut self) -> Task<Message> {
        let Some(review) = self.review.take() else {
            return Task::none();
        };
        let toast = self.toast_removal(&review);
        if let Some((walk, root)) = self.pending_admin.take() {
            // Read before the removals, it would show them again.
            if review.removed.is_empty() {
                return Task::batch([toast, self.show_admin_walk(walk, &root)]);
            }
            self.note = Some(
                "The administrator scan ended before you deleted. Scan again to see the result."
                    .into(),
            );
        }
        toast
    }

    fn toast_removal(&mut self, review: &Review) -> Task<Message> {
        let Some(mut text) = review.removed_text() else {
            return Task::none();
        };
        // On its own line: a narrow window has no room for both beside Undo.
        if let Some(note) = review.trash_note() {
            text.push_str(&format!("\n{note}"));
        }
        let lines = text.lines().count() as u16;
        let mut toast = Toast::new(text).duration(toaster::Duration::Long);
        let items = review.in_the_trash();
        if !items.is_empty() {
            self.undo_count += 1;
            let number = self.undo_count;
            self.undo.push(Undo {
                number,
                scan_id: self.scan_id,
                items,
            });
            toast = toast.action("Undo".into(), move |id| Message::Undo(number, id));
        }
        self.say_toast(toast, lines)
    }

    fn say_toast(&mut self, toast: Toast<Message>, lines: u16) -> Task<Message> {
        // One at a time: it is what the room under the bars is for.
        self.toasts = Toasts::new(Message::CloseToast);
        self.said += 1;
        self.toast_lines = Some(lines);
        let said = self.said;
        self.toasts.push(toast).map(move |message| {
            cosmic::Action::App(match message {
                Message::CloseToast(id) => Message::ToastExpired(said, id),
                other => other,
            })
        })
    }

    pub(super) fn close_toast(&mut self, id: cosmic::widget::toaster::ToastId) {
        self.toasts.remove(id);
        self.toast_lines = None;
    }

    /// Puts the items of removal `number` back, on a worker thread.
    pub(super) fn undo(&mut self, number: u64) -> Task<Message> {
        let Some(at) = self.undo.iter().position(|u| u.number == number) else {
            return Task::none();
        };
        let Undo { scan_id, items, .. } = self.undo.remove(at);
        // The message about the removal no longer holds.
        self.toasts = Toasts::new(Message::CloseToast);
        self.toast_lines = None;
        let home = self.home.clone();
        say!("{} putting {} items back", clock(), items.len());
        let unfinished = Unfinished::start();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    let _unfinished = unfinished;
                    items
                        .into_iter()
                        .map(|(id, t)| {
                            let done = scanner::restore(&t, &home);
                            (id, t.path, done)
                        })
                        .collect()
                })
                .await
                .unwrap_or_default()
            },
            move |r| cosmic::Action::App(Message::Restored(scan_id, r)),
        )
    }

    pub(super) fn restored(
        &mut self,
        scan_id: u64,
        results: Vec<(NodeId, PathBuf, Result<(), String>)>,
    ) -> Task<Message> {
        let failed: Vec<&String> = results.iter().filter_map(|r| r.2.as_ref().err()).collect();
        if let Some(first) = failed.first() {
            say!("{} {} items not put back", clock(), failed.len());
            self.note = Some(match failed.len() - 1 {
                0 => (*first).clone(),
                more => format!("{first} (and {more} more)"),
            });
        }
        let back = results.iter().filter(|r| r.2.is_ok());
        let count = back.clone().count() as u64;
        let told = match count {
            0 => Task::none(),
            _ => {
                let text = format!("{} put back", crate::view::items(count));
                let toast = Toast::new(text).duration(toaster::Duration::Short);
                self.say_toast(toast, 1)
            }
        };
        // Another scan has its own tree, which may have been read without them.
        if scan_id != self.scan_id {
            let Some(root) = self.root_path() else {
                return Task::batch([told, self.load_disks()]);
            };
            return match back.into_iter().any(|r| r.1.starts_with(&root)) {
                true => Task::batch([told, self.scan(&root)]),
                false => told,
            };
        }
        for (id, ..) in back {
            match self.pending_removals.iter().position(|p| p.0 == *id) {
                Some(at) => {
                    self.pending_removals.remove(at);
                }
                None => self.pending_restores.push(*id),
            }
        }
        self.lists_stale = true;
        Task::batch([told, self.load_disks(), self.catch_up()])
    }

    /// A plain Enter: the dialog's main button, else open what is selected.
    pub(super) fn enter(&mut self) -> Task<Message> {
        let Some(review) = &self.review else {
            return self.shortcut(Shortcut::Open);
        };
        match review.enter() {
            Some(answer) => self.answer(answer),
            None => Task::none(),
        }
    }

    fn answer(&mut self, answer: Answer) -> Task<Message> {
        self.handle(match answer {
            Answer::Trash => Message::ReviewGo(Removal::Trash),
            Answer::Back => Message::ReviewBack,
            Answer::AdminBack => Message::ReviewAdminBack,
            Answer::Close => Message::ReviewClose,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Flags;
    use crate::view;
    use cosmic::app::Core;
    use cosmic::Application;
    use cosmic_ext_parts::named::screen::Screen;
    use scanner::fs_filter::MountTable;
    use scanner::{Failure, NodeKind, Walk, WalkOptions, ROOT};
    use std::sync::Arc;

    /// An app looking at a made-up folder holding one file, which is
    /// selected. No task it returns is run, so nothing on disk is touched.
    fn app() -> (tempfile::TempDir, App, NodeId) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("a")).unwrap();
        std::fs::write(dir.path().join("a/f"), "x").unwrap();
        let mut app = App::init(Core::default(), Flags { path: None }).0;
        let walk = Walk::start(dir.path(), WalkOptions::default()).unwrap();
        while !walk.progress().done {
            std::thread::sleep(Duration::from_millis(5));
        }
        app.browse.refresh(&walk.tree());
        let id = walk.tree().children(ROOT).next().unwrap();
        app.walk = Some(Arc::new(walk));
        app.select(id);
        (dir, app, id)
    }

    /// A review of one made-up item, at its first step.
    fn review(app: &mut App, id: NodeId) -> PathBuf {
        let path = PathBuf::from("/nowhere/demo/a");
        let target = Target {
            path: path.clone(),
            dev: 1,
            ino: 2,
            kind: NodeKind::Dir,
            newest: None,
            file: None,
            only: None,
        };
        app.review = Some(Review::new(
            vec![(id, target, 10)],
            &PathBuf::from("/nowhere/home"),
            &MountTable::from_mountinfo(""),
        ));
        path
    }

    /// Every step of the dialog, from every other: the button the keyboard starts on has it in the first frame.
    #[test]
    fn the_keyboard_is_on_the_dialogs_button_after_every_step() {
        let (_dir, mut app, id) = app();
        review(&mut app, id);
        let asked = app.review.take().unwrap();
        let with = |change: &dyn Fn(&mut Review)| {
            let mut r = asked.clone();
            change(&mut r);
            r
        };
        let trash = |r: &mut Review| r.items[0].in_trash = true;
        let fail = |denied: bool| {
            move |r: &mut Review| {
                r.stage = Stage::Done;
                r.failed.push((
                    r.items[0].target.path.clone(),
                    Failure {
                        message: "a: no".into(),
                        denied,
                        ..Failure::default()
                    },
                ));
            }
        };
        let steps = [
            ("choose", with(&|_| ())),
            ("nothing chosen", with(&|r| r.toggle(0))),
            ("in the Trash", with(&trash)),
            ("confirm", with(&|r| r.stage = Stage::Confirm)),
            ("counting", with(&|r| r.stage = Stage::Counting)),
            ("removing", with(&|r| r.stage = Stage::Removing { next: 0 })),
            ("done", with(&fail(false))),
            ("done, denied", with(&fail(true))),
            ("confirm admin", with(&|r| r.stage = Stage::ConfirmAdmin)),
            ("admin", with(&|r| r.stage = Stage::AdminRemoving)),
        ];
        let main = &view::DIALOG_MAIN;
        for (from, a) in &steps {
            for (to, b) in &steps {
                let mut screen = Screen::new(900.0, 700.0);
                screen.show(view::review(&app, a), Some(main));
                let first = screen.show(view::review(&app, b), Some(main));
                let next = screen.show(view::review(&app, b), None);
                let want = !matches!(b.stage, Stage::Removing { .. } | Stage::AdminRemoving);
                let want = want.then(|| (**main).clone());
                assert_eq!((first, next), (want.clone(), want), "{from} to {to}");
            }
        }
    }

    fn stage(app: &App) -> Option<Stage> {
        app.review.as_ref().map(|r| r.stage.clone())
    }

    #[test]
    fn keys_do_nothing_behind_the_dialog() {
        let (_dir, mut app, id) = app();
        review(&mut app, id);
        app.review.as_mut().unwrap().toggle(0);
        for message in [
            Message::Key(Shortcut::Mark),
            Message::Key(Shortcut::Open),
            Message::Enter,
        ] {
            let _ = app.update(message);
        }
        assert!(!app.marks.has(id));
        assert_eq!(app.browse.crumbs.len(), 1, "no folder was opened");
        app.review = None;
        let _ = app.update(Message::Key(Shortcut::Mark));
        assert!(app.marks.has(id), "the same key without the dialog");
        let _ = app.update(Message::Enter);
        assert_eq!(app.browse.crumbs.len(), 2);
    }

    #[test]
    fn enter_moves_to_the_trash_and_never_deletes() {
        let (_dir, mut app, id) = app();
        review(&mut app, id);
        let _ = app.update(Message::ReviewGo(Removal::Permanent));
        let _ = app.update(Message::Enter);
        assert_eq!(stage(&app), Some(Stage::Confirm));
        let _ = app.on_escape();
        assert_eq!(stage(&app), Some(Stage::Choose), "Escape goes back");
        let _ = app.update(Message::Enter);
        assert!(matches!(stage(&app), Some(Stage::Removing { .. })));
        assert_eq!(app.review.as_ref().unwrap().how, Removal::Trash);
    }

    #[test]
    fn a_clean_removal_closes_the_dialog_and_offers_undo() {
        let (_dir, mut app, id) = app();
        let path = review(&mut app, id);
        let _ = app.update(Message::ReviewGo(Removal::Trash));
        let _ = app.update(Message::Removed(path, Ok(Default::default())));
        assert_eq!(stage(&app), None);
        assert_eq!(app.undo.len(), 1);
        assert_eq!(app.undo[0].items[0].0, id);
    }

    #[test]
    fn a_failed_removal_keeps_the_dialog_and_nothing_to_undo_yet() {
        let (_dir, mut app, id) = app();
        let path = review(&mut app, id);
        let _ = app.update(Message::ReviewGo(Removal::Trash));
        let why = Failure::from("busy".to_string());
        let _ = app.update(Message::Removed(path, Err(why)));
        assert_eq!(stage(&app), Some(Stage::Done));
        assert!(app.undo.is_empty());
        let _ = app.update(Message::Enter);
        assert_eq!(stage(&app), None, "Enter closes it");
    }

    #[test]
    fn the_menus_undo_takes_back_the_latest_removal_only() {
        let (_dir, mut app, id) = app();
        for _ in 0..2 {
            let path = review(&mut app, id);
            let _ = app.update(Message::ReviewGo(Removal::Trash));
            let _ = app.update(Message::Removed(path, Ok(Default::default())));
        }
        assert!(app.can_undo());
        let _ = app.update(Message::UndoLast);
        let left: Vec<u64> = app.undo.iter().map(|u| u.number).collect();
        assert_eq!(left, [1]);
    }

    #[test]
    fn what_was_put_back_is_in_the_tree_again() {
        let (_dir, mut app, id) = app();
        let walk = app.walk.clone().unwrap();
        walk.try_tree_mut().unwrap().remove(id);
        let path = PathBuf::from("/nowhere/demo/a");
        let _ = app.update(Message::Restored(
            app.scan_id,
            vec![(id, path.clone(), Err("a: it is gone".into()))],
        ));
        assert!(!walk.tree().is_live(id));
        assert_eq!(app.note.as_deref(), Some("a: it is gone"));
        let _ = app.update(Message::Restored(app.scan_id, vec![(id, path, Ok(()))]));
        assert!(walk.tree().is_live(id));
    }

    #[test]
    fn what_went_to_the_trash_still_counts_there_until_undo() {
        let (dir, mut app, id) = app();
        let walk = app.walk.clone().unwrap();
        let total = || walk.tree().size(ROOT, scanner::SizeMode::Allocated);
        let before = total();
        let path = review(&mut app, id);
        let _ = app.update(Message::ReviewGo(Removal::Trash));
        // As the move leaves it: a Trash that the scan did not see.
        let files = dir.path().join(".local/share/Trash/files");
        std::fs::create_dir_all(&files).unwrap();
        let held = files.join("a");
        let done = scanner::Removed {
            freed: 0,
            held: Some(held.clone()),
            left: 0,
        };
        let _ = app.update(Message::Removed(path.clone(), Ok(done)));
        assert_eq!(walk.tree().find(&held), Some(id));
        assert_eq!(walk.tree().find(&dir.path().join("a")), None);
        assert!(total() >= before);
        assert!(app.browse.selected.is_none());
        let _ = app.update(Message::Restored(app.scan_id, vec![(id, path, Ok(()))]));
        assert_eq!(walk.tree().find(&dir.path().join("a")), Some(id));
    }

    #[test]
    fn marks_stay_through_a_new_scan_while_their_items_exist() {
        let (dir, mut app, _) = app();
        std::fs::write(dir.path().join("gone"), "x").unwrap();
        let scan = |app: &mut App, message| {
            let _ = app.update(message);
            while app.scanning() {
                std::thread::sleep(Duration::from_millis(200));
                let _ = app.update(Message::Tick);
            }
        };
        scan(&mut app, Message::Scan(dir.path().to_path_buf()));
        let find = |app: &App, name: &str| {
            let tree = app.walk.as_ref().unwrap().tree();
            tree.find(&dir.path().join(name)).unwrap()
        };
        let marked = |app: &App| {
            let tree = app.walk.as_ref().unwrap().tree();
            let ids = app.marks.ids().iter();
            ids.map(|&id| tree.path(id)).collect::<Vec<_>>()
        };
        for name in ["a/f", "gone"] {
            let id = find(&app, name);
            let _ = app.update(Message::Mark(id));
        }
        std::fs::remove_file(dir.path().join("gone")).unwrap();
        scan(&mut app, Message::Rescan);
        assert_eq!(marked(&app), [dir.path().join("a/f")]);
        // Down into the folder and up to the one above it again.
        scan(&mut app, Message::Scan(dir.path().join("a")));
        scan(&mut app, Message::ScanParent);
        assert_eq!(marked(&app), [dir.path().join("a/f")]);
    }

    /// Two copies of one file, one of them in a folder: the last one is not
    /// ticked in any way a person can ask for it, and the app says why.
    #[test]
    fn the_last_copy_is_not_ticked_and_the_app_says_so() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("a")).unwrap();
        std::fs::write(dir.path().join("a/f"), "same").unwrap();
        std::fs::write(dir.path().join("g"), "same").unwrap();
        let mut app = App::init(Core::default(), Flags { path: None }).0;
        let walk = Walk::start(dir.path(), WalkOptions::default()).unwrap();
        while !walk.progress().done {
            std::thread::sleep(Duration::from_millis(5));
        }
        let walk = Arc::new(walk);
        app.browse.refresh(&walk.tree());
        app.walk = Some(walk.clone());
        let id = |name: &str| walk.tree().find(&dir.path().join(name)).unwrap();
        let (folder, inside, other) = (id("a"), id("a/f"), id("g"));
        let search = || {
            let files = scanner::dupes::candidates(&walk.tree(), 1, dir.path());
            let search = scanner::Dupes::start(files);
            while !search.progress().done {
                std::thread::sleep(Duration::from_millis(5));
            }
            let mut ready = crate::dupes::ready(&walk.tree(), search.take_found().unwrap(), 1);
            ready.targets.clear();
            ready
        };
        let generation = app.dupes.generation;
        let _ = app.update(Message::DupesReady(generation, search()));
        let _ = app.update(Message::Mark(other));
        assert!(app.marks.has(other) && app.note.is_none());
        for (name, ask) in [
            ("a tick", Message::Mark(inside)),
            ("its folder", Message::Mark(folder)),
            ("Select all", Message::MarkAll(vec![inside])),
        ] {
            app.note = None;
            let _ = app.update(ask);
            assert_eq!(app.marks.ids(), [other], "{name}");
            assert!(app.note.take().unwrap().starts_with("One copy"), "{name}");
        }
        app.select(inside);
        let _ = app.update(Message::Key(Shortcut::Mark));
        assert_eq!(app.marks.ids(), [other], "the key");
        assert!(app.note.take().is_some());

        // Both ticked before there was a search to say that they are copies.
        app.dupes.reset();
        let _ = app.update(Message::Mark(folder));
        assert_eq!(app.marks.ids().len(), 2);
        let generation = app.dupes.generation;
        let _ = app.update(Message::DupesReady(generation, search()));
        assert_eq!(app.marks.ids().len(), 1);
        assert!(app.note.unwrap().contains("no longer selected"));
    }
}
