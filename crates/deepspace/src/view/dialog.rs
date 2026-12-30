use super::*;
use crate::review::Item;
use crate::words;
use cosmic_ext_parts::named::alone;
use std::sync::LazyLock;

// ---- review bar

pub(crate) fn review_bar(app: &App) -> Element<'_, Message> {
    let sp = theme::spacing();
    let total = match &app.walk {
        Some(w) => app.marks.total(&w.tree(), app.browse.mode),
        None => 0,
    };
    let count = app.marks.ids().len() as u64;
    container(
        row::with_capacity(3)
            .spacing(sp.space_s)
            .align_y(Alignment::Center)
            .push(
                text::heading(fl!(
                    "selected-total",
                    count = count,
                    shown = thousands(count),
                    size = format_size(total)
                ))
                .width(Length::Fill),
            )
            .push(button::text(fl!("clear")).on_press(Message::ClearMarks))
            // Removing while the scan runs would leave its totals wrong.
            .push(
                button::suggested(fl!("review"))
                    .on_press_maybe((!app.scanning()).then_some(Message::Review)),
            ),
    )
    .padding([sp.space_xs, sp.space_s])
    .class(theme::Container::Card)
    .into()
}

// ---- review dialog

/// The button the keyboard starts on: the main one, or where that one would
/// delete, the way back.
pub(crate) static DIALOG_MAIN: LazyLock<widget::Id> =
    LazyLock::new(|| widget::Id::new("review-main"));

/// `b` as the button the keyboard starts on. The buttons beside it differ from
/// step to step.
fn starts_on<'a>(b: button::TextButton<'a, Message>) -> Element<'a, Message> {
    alone(b.id(DIALOG_MAIN.clone()))
}

/// The height of the review's list, whatever is ticked in it.
fn list_height(r: &Review) -> Length {
    let sp = theme::spacing();
    // A name over a caption, and the gap to the next item.
    let row = 38.0 + f32::from((sp.space_xxxs + sp.space_xxs) / 2);
    Length::Fixed((r.items.len() as f32 * row).clamp(row, 320.0))
}

/// An item's name over `sub`, with its size.
fn item_row<'a>(
    tick: Option<Element<'a, Message>>,
    it: &'a Item,
    sub: String,
) -> Element<'a, Message> {
    let name = it.target.path.file_name().map_or_else(
        || it.target.path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    row::with_capacity(3)
        .spacing(theme::spacing().space_s)
        .align_y(Alignment::Center)
        .push_maybe(tick)
        .push(
            column::with_capacity(2)
                .push(one_line(text::body(name)))
                .push(one_line(text::caption(sub)))
                .width(Length::Fill),
        )
        .push(text::body(format_size(it.size)))
        .into()
}

pub fn review<'a>(app: &'a App, r: &'a Review) -> Element<'a, Message> {
    let sp = theme::spacing();
    let tree = app.walk.as_ref().map(|w| w.tree());
    let label = |p: &'a Path| {
        let root = tree.as_ref().map(|t| t.root_path().to_path_buf());
        let parent = root
            .as_deref()
            .and_then(Path::parent)
            .unwrap_or(Path::new("/"));
        p.strip_prefix(parent).unwrap_or(p).display().to_string()
    };
    let total = format_size(r.chosen_size());
    let count = r.chosen().count() as u64;
    let d = widget::dialog().width(Length::Fill).max_width(620.0);
    match &r.stage {
        Stage::Choose => {
            let mut list = column::with_capacity(r.items.len()).spacing(sp.space_xxxs);
            for (i, it) in r.items.iter().enumerate() {
                let sub = match it.refused {
                    Some(why) => fl!("cant-be-deleted", why = words::said(why)),
                    None if it.is_trash => {
                        fl!("empties-trash", path = label(&it.target.path))
                    }
                    None if it.in_trash => {
                        fl!("already-in-trash", path = label(folder(&it.target.path)))
                    }
                    None if crate::browse::app_data(&it.target.path, &app.home) => {
                        fl!("app-data")
                    }
                    None => label(folder(&it.target.path)),
                };
                let mut cb = widget::checkbox(it.keep);
                let toggle = it.refused.is_none().then_some(Message::ReviewToggle(i));
                if toggle.is_some() {
                    cb = cb.on_toggle(move |_| Message::ReviewToggle(i));
                }
                list = list.push(item_row(Some(check_place(cb, toggle)), it, sub));
            }
            let movable = r.acting(Removal::Trash).count();
            let chosen = r.chosen().count();
            // It only asks; the button that deletes is the red one.
            let permanent = button::standard(fl!("delete-permanently-more"))
                .on_press_maybe((chosen > 0).then_some(Message::ReviewGo(Removal::Permanent)));
            let mut body = if chosen > 0 && movable == 0 {
                fl!("only-permanently")
            } else {
                fl!("trash-keeps-space")
            };
            if movable > 0 && movable < chosen {
                let names: Vec<_> = r
                    .chosen()
                    .filter(|i| i.in_trash)
                    .filter_map(|i| Some(i.target.path.file_name()?.to_string_lossy()))
                    .collect();
                let names = shortened(&names.join(", "), 120);
                let only = fl!("only-permanent-deletes", names = names);
                body = fl!("two-sentences", first = body, second = only);
            }
            let d = d
                .title(fl!(
                    "delete-question",
                    count = count,
                    shown = thousands(count),
                    size = total.as_str()
                ))
                .body(body)
                .control(widget::scrollable(list).height(list_height(r)))
                .secondary_action({
                    // With nothing to move, the keyboard waits on Cancel.
                    let cancel = button::standard(fl!("cancel")).on_press(Message::ReviewClose);
                    if movable == 0 {
                        starts_on(cancel)
                    } else {
                        cancel.into()
                    }
                });
            if chosen > 0 && movable == 0 {
                d.primary_action(permanent).into()
            } else {
                let trash = button::suggested(fl!("move-to-trash"))
                    .on_press_maybe((movable > 0).then_some(Message::ReviewGo(Removal::Trash)));
                let trash = if movable > 0 {
                    starts_on(trash)
                } else {
                    trash.into()
                };
                d.primary_action(trash).tertiary_action(permanent).into()
            }
        }
        // As tall as the step before it, so the dialog's top edge and its
        // buttons stay where they are.
        Stage::Confirm if r.emptying => d
            .icon(icon::from_name("dialog-warning-symbolic").size(48))
            .title(fl!("empty-trash-question"))
            .body(fl!(
                "will-be-deleted-items",
                count = r.asked_items(),
                shown = thousands(r.asked_items()),
                size = total.as_str()
            ))
            .primary_action(
                button::destructive(fl!("empty-trash")).on_press(Message::ReviewConfirm),
            )
            .secondary_action(starts_on(
                button::standard(fl!("cancel")).on_press(Message::ReviewClose),
            ))
            .into(),
        Stage::Confirm => d
            .control(
                widget::scrollable(r.chosen().fold(
                    column::with_capacity(r.items.len()).spacing(sp.space_xxxs),
                    |list, it| list.push(item_row(None, it, label(&it.target.path))),
                ))
                .height(list_height(r)),
            )
            .icon(icon::from_name("dialog-warning-symbolic").size(48))
            .title(fl!(
                "delete-permanently-question",
                count = count,
                shown = thousands(count)
            ))
            .body(fl!("will-be-deleted", size = total.as_str()))
            .primary_action(
                button::destructive(fl!("delete-permanently")).on_press(Message::ReviewConfirm),
            )
            .secondary_action(starts_on(
                button::standard(fl!("back")).on_press(Message::ReviewBack),
            ))
            .into(),
        Stage::Counting => d
            .title(fl!("looking-at-trash"))
            .control(widget::indeterminate_linear())
            .secondary_action(starts_on(
                button::standard(fl!("cancel")).on_press(Message::ReviewClose),
            ))
            .into(),
        Stage::Removing { .. } => {
            let (done, all) = r.progress();
            let title = if r.how == Removal::Trash {
                fl!("moving-to-trash")
            } else {
                fl!("deleting")
            };
            let stop = if r.stopping {
                button::standard(fl!("stopping"))
            } else {
                button::standard(fl!("stop")).on_press(Message::ReviewStop)
            };
            // A folder is deleted file by file; a move to the Trash is one step.
            let inside = app.to_remove;
            let (progress, share) = if r.how == Removal::Permanent && inside > all as u64 {
                let gone = app.watch.removed.load(std::sync::atomic::Ordering::Relaxed);
                let gone = gone.min(inside);
                (
                    fl!("files-of", done = thousands(gone), all = thousands(inside)),
                    gone as f32 / inside.max(1) as f32,
                )
            } else {
                (
                    fl!("done-of", done = done.to_string(), all = all.to_string()),
                    done as f32 / all.max(1) as f32,
                )
            };
            d.title(title)
                .body(progress)
                .control(widget::determinate_linear(share).width(Length::Fill))
                .secondary_action(stop)
                .into()
        }
        Stage::Done => {
            let mut body = match r.removed_text() {
                Some(done) => fl!("sentence", text = done),
                None => fl!("sentence", text = r.nothing_text()),
            };
            for more in [r.kept_text(), r.trash_note()].into_iter().flatten() {
                let more = fl!("sentence", text = more);
                body = fl!("two-sentences", first = body, second = more);
            }
            if let Some(e) = &r.admin_error {
                body = fl!("two-sentences", first = body, second = e.as_str());
            }
            let denied = r.denied().count();
            let mut failed = column::with_capacity(r.failed.len()).spacing(sp.space_xxxs);
            for (p, f) in &r.failed {
                let name = p.file_name().map(|n| format!("{}: ", n.to_string_lossy()));
                let why = name
                    .as_deref()
                    .and_then(|n| f.message.strip_prefix(n))
                    .unwrap_or(&f.message);
                let why = words::said(why);
                let said = column::with_capacity(2)
                    .push(one_line(text::body(label(p))))
                    .push(text::caption(capitalized(&why)))
                    .width(Length::Fill);
                let admin = (f.denied && denied == 1).then(|| {
                    button::standard(fl!("delete-as-admin-more")).on_press(Message::ReviewAdmin)
                });
                failed = failed.push(
                    row::with_capacity(2)
                        .spacing(sp.space_xxs)
                        .align_y(Alignment::Center)
                        .push(said)
                        .push_maybe(admin),
                );
            }
            let alone: Vec<_> = r.left_alone().collect();
            for (it, why) in &alone {
                failed = failed.push(
                    column::with_capacity(2)
                        .push(one_line(text::body(label(&it.target.path))))
                        .push(text::caption(why.clone())),
                );
            }
            let title = match r.failed.len() as u64 {
                _ if r.emptying && !r.emptied() => fl!("trash-not-emptied"),
                0 => fl!("done-with-problems"),
                n => match r.how {
                    Removal::Trash => {
                        fl!("could-not-be-moved", count = n, shown = thousands(n))
                    }
                    Removal::Permanent => {
                        fl!("could-not-be-deleted", count = n, shown = thousands(n))
                    }
                },
            };
            let mut d = d.title(title).body(body);
            if !r.failed.is_empty() || !alone.is_empty() {
                d = d.control(widget::scrollable(failed).height(Length::Shrink));
            }
            // With one such item the button is on its row.
            if denied > 1 {
                d = d.tertiary_action(
                    button::standard(fl!(
                        "delete-items-as-admin",
                        count = (denied as u64),
                        shown = thousands(denied as u64)
                    ))
                    .on_press(Message::ReviewAdmin),
                );
            }
            d.primary_action(starts_on(
                button::suggested(fl!("close-button")).on_press(Message::ReviewClose),
            ))
            .into()
        }
        Stage::ConfirmAdmin => {
            let denied: Vec<_> = r.denied().collect();
            let size = format_size(denied.iter().map(|i| i.size).sum());
            let mut list = column::with_capacity(denied.len()).spacing(sp.space_xxxs);
            for it in &denied {
                list = list.push(
                    row::with_capacity(2)
                        .push(one_line(text::body(label(&it.target.path))).width(Length::Fill))
                        .push(text::body(format_size(it.size))),
                );
            }
            let n = denied.len() as u64;
            d.icon(icon::from_name("dialog-warning-symbolic").size(48))
                .title(fl!(
                    "delete-as-admin-question",
                    count = n,
                    shown = thousands(n)
                ))
                .body(fl!("admin-explanation", size = size))
                .control(widget::scrollable(list).height(Length::Fixed({
                    // One line of body text and the gap to the next.
                    let row = 21.0 + f32::from(sp.space_xxs);
                    (denied.len() as f32 * row).clamp(row, 240.0)
                })))
                .primary_action(
                    button::destructive(fl!("delete-permanently")).on_press(Message::ReviewAdminGo),
                )
                .secondary_action(starts_on(
                    button::standard(fl!("back")).on_press(Message::ReviewAdminBack),
                ))
                .into()
        }
        Stage::AdminRemoving => d
            .title(fl!("deleting-as-admin"))
            .body(fl!("waiting-for-password"))
            .control(widget::indeterminate_linear())
            .into(),
    }
}

/// `text` starting with a capital.
fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

/// The folder `path` is in.
fn folder(path: &Path) -> &Path {
    path.parent().unwrap_or(path)
}
