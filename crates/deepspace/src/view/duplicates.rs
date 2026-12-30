use super::*;
use crate::dupes::{self, Phase};
use crate::words;

// ---- duplicates page

static MIN_SIZE_NAMES: std::sync::LazyLock<Vec<&'static str>> =
    std::sync::LazyLock::new(|| dupes::MIN_SIZES.iter().map(|&(_, n)| n).collect());

pub(crate) fn duplicates(app: &App, size: cosmic::iced::Size) -> Element<'_, Message> {
    let sp = theme::spacing();
    let body: Element<'_, Message> = if app.scanning() {
        container(text::body(fl!("after-scan")))
            .center(Length::Fill)
            .into()
    } else {
        let mut col = column::with_capacity(4)
            .spacing(sp.space_s)
            .push(
                column::with_capacity(2)
                    .push(text::title4(fl!("duplicates-title")))
                    .push(text::caption(fl!("duplicates-about"))),
            )
            .push(controls(app));
        if app.dupes.is_done() {
            col = col.push(results(app));
        }
        col.into()
    };
    let list = container(body)
        .padding(sp.space_s)
        .width(Length::Fill)
        .height(Length::Fill)
        .class(theme::Container::Card);
    // With nothing listed there is no item to say more about.
    if app.dupes.live.is_empty() && app.browse.selected.is_none() {
        return list.into();
    }
    with_details(app, list.into(), size)
}

fn controls(app: &App) -> Element<'_, Message> {
    let sp = theme::spacing();
    let d = &app.dupes;
    match &d.phase {
        Phase::Listing | Phase::Preparing => {
            row::with_capacity(2)
                .spacing(sp.space_s)
                .align_y(Alignment::Center)
                .push(text::body(if matches!(d.phase, Phase::Listing) {
                    fl!("listing-files")
                } else {
                    fl!("checking-copies")
                }))
                .push(button::standard(fl!("stop")).on_press_maybe(
                    matches!(d.phase, Phase::Listing).then_some(Message::DupesStop),
                ))
                .into()
        }
        Phase::Running(_) => {
            let p = d.progress;
            row::with_capacity(3)
                .spacing(sp.space_s)
                .align_y(Alignment::Center)
                .push(widget::progress_bar::determinate_linear(d.shown).width(Length::Fill))
                .push(text::body(fl!(
                    "read-of-total",
                    read = format_size(p.read),
                    total = format_size(p.total)
                )))
                .push(button::standard(fl!("stop")).on_press(Message::DupesStop))
                .into()
        }
        _ => {
            let size = dupes::MIN_SIZES.iter().position(|&(n, _)| n == d.min_size);
            let mut r = row::with_capacity(5)
                .spacing(sp.space_xs)
                .align_y(Alignment::Center)
                .push(text::body(fl!("files-of-at-least")))
                .push(widget::dropdown(MIN_SIZE_NAMES.as_slice(), size, |i| {
                    Message::DupesMin(dupes::MIN_SIZES[i].0)
                }));
            let label = if matches!(d.phase, Phase::Done) {
                fl!("search-again")
            } else {
                fl!("find-duplicates")
            };
            // The bar under marked items has the accent then.
            let find = if app.marks.is_empty() {
                button::suggested(label)
            } else {
                button::standard(label)
            };
            r = r.push(find.on_press(Message::DupesFind));
            if matches!(d.phase, Phase::Stopped) {
                r = r.push(text::caption(fl!("search-stopped")));
            }
            r.wrap().into()
        }
    }
}

fn results(app: &App) -> Element<'_, Message> {
    let sp = theme::spacing();
    let d = &app.dupes;
    if d.live.is_empty() {
        return nothing("edit-copy-symbolic", fl!("no-duplicates"));
    }
    let groups = d.live.len() as u64;
    let mut summary = fl!(
        "duplicates-summary",
        items_count = d.live_copies,
        items_shown = thousands(d.live_copies),
        groups_count = groups,
        groups_shown = thousands(groups),
        size = format_size(d.wasted)
    );
    if d.skipped > 0 {
        let skipped = d.skipped.to_string();
        summary = fl!("duplicates-skipped", summary = summary, skipped = skipped);
    }
    let mut list = column::with_capacity(d.live.len().min(dupes::SHOWN_GROUPS) * 2 + 1);
    for l in d.live.iter().take(dupes::SHOWN_GROUPS) {
        let g = &d.groups[l.group];
        let mut head = row::with_capacity(2)
            .spacing(sp.space_s)
            .push(text::heading(fl!(
                "group-heading",
                size = format_size(g.size),
                copies = l.copies.len().to_string(),
                wasted = format_size(l.free)
            )));
        if g.tie {
            head = head.push(text::caption(fl!("same-date")));
        }
        list = list.push(container(head.align_y(Alignment::Center)).padding([
            sp.space_s,
            sp.space_xs,
            sp.space_xxs,
            sp.space_xs,
        ]));
        for (i, (&c, view)) in l.copies.iter().zip(&l.views).enumerate() {
            let project = g.in_project.contains(&g.copies[c].id);
            list = list.push(copy_row(
                app,
                &g.copies[c],
                *view,
                i == 0 && !g.tie,
                project,
            ));
        }
    }
    if d.live.len() > dupes::SHOWN_GROUPS {
        list = list.push(
            container(text::caption({
                let n = (d.live.len() - dupes::SHOWN_GROUPS) as u64;
                fl!("groups-not-listed", count = n, shown = thousands(n))
            }))
            .padding(sp.space_s),
        );
    }
    column::with_capacity(2)
        .spacing(sp.space_xxs)
        .push(text::caption(summary))
        .push(widget::scrollable(list).height(Length::Fill))
        .into()
}

fn copy_row<'a>(
    app: &'a App,
    r: &'a FileRow,
    view: dupes::CopyView,
    oldest: bool,
    project: bool,
) -> Element<'a, Message> {
    let sp = theme::spacing();
    let (marked, blocked) = (view.marked, view.blocked);
    let selected = app.browse.selected.as_ref().is_some_and(|d| d.id == r.id);
    let id = r.id;
    let mark =
        widget::checkbox(marked).on_toggle_maybe((!blocked).then_some(move |on| marking(id, on)));
    let boxed = check_place(mark, (!blocked).then(|| marking(id, !marked)));
    let when = date(r.mtime).unwrap_or_default();
    let when = if oldest {
        fl!("oldest", date = when)
    } else {
        when
    };
    let line = row::with_capacity(3)
        .spacing(sp.space_s)
        .align_y(Alignment::Center)
        .push(boxed)
        .push(
            column::with_capacity(2)
                .push(one_line(text::body(r.name.as_str())))
                .push(one_line(text::caption(
                    [
                        project.then(|| fl!("in-code-project")),
                        r.links.map(words::link_note),
                        Some(r.folder.clone()),
                    ]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · "),
                )))
                .width(Length::Fill),
        )
        .push(text::body(when));
    let cell = button::custom(line)
        .padding([sp.space_xxs, sp.space_xs])
        .width(Length::Fill)
        .class(theme::Button::ListItem(corners()))
        .selected(selected)
        .on_press(Message::Select(r.id));
    let row = with_menu(app, r.id, false, mouse_area(cell));
    if blocked {
        tip(row, fl!("last-copy-stays"))
    } else {
        row
    }
}
