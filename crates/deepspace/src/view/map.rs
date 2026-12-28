use super::*;

// ---- browse page

pub(crate) fn browse(app: &App) -> Element<'_, Message> {
    widget::responsive(move |size| {
        let sp = theme::spacing();
        let main: Element<'_, Message> = match app.page {
            Page::Map => {
                let beside = if size.width >= SIDE_BY_SIDE {
                    PANEL_W
                } else {
                    0.0
                };
                let top = row::with_capacity(2)
                    .align_y(Alignment::Center)
                    .push(
                        container(crumbs(app, size.width - beside - BESIDE_CRUMBS))
                            .width(Length::Fill),
                    )
                    .push(chart_switch(app));
                if size.width >= SIDE_BY_SIDE {
                    let chart = column::with_capacity(2).push(top).push(chart(app));
                    row::with_capacity(2)
                        .spacing(sp.space_xs)
                        .push(chart.width(Length::Fill))
                        .push(panel(app, false).width(Length::Fixed(PANEL_W)))
                        .into()
                } else {
                    let list = panel(app, true)
                        .width(Length::Fill)
                        .height(Length::FillPortion(1));
                    let mut col = column::with_capacity(2).spacing(sp.space_xs);
                    // Too short for both: the list stays.
                    col = if size.height >= CHART_AND_LIST {
                        let chart = column::with_capacity(2).push(top).push(chart(app));
                        col.push(chart.height(Length::FillPortion(1)))
                    } else {
                        col.push(top)
                    };
                    col.push(list).into()
                }
            }
            page => {
                let found = finder(app, page, size);
                match app.progress.filter(|p| !p.done && app.scanning()) {
                    // The other pages wait for the scan, so they show how it goes.
                    Some(p) => column::with_capacity(2)
                        .spacing(sp.space_xs)
                        .push(found)
                        .push(
                            column::with_capacity(2)
                                .spacing(sp.space_xxxs)
                                .push(scan_bar(&app.bar))
                                .push(text::caption(format!("Scanning… {}", items(p.entries)))),
                        )
                        .into(),
                    None => found,
                }
            }
        };
        // A page list beside the page already keeps its own distance.
        let left = if app.shape().sidebar == Sidebar::Beside {
            0
        } else {
            sp.space_xs
        };
        container(main)
            .padding([0, sp.space_xs, sp.space_xs, left])
            .into()
    })
    .into()
}

// ---- sidebar

pub(crate) fn sidebar(app: &App, over: bool) -> Element<'_, Message> {
    let sp = theme::spacing();
    let sizes = app.lists.as_ref();
    let nav = |icon_name, label: &str, page, size: Option<u64>| -> Element<'_, Message> {
        let mut r = sidebar::row(label, Message::Page(page))
            .icon(icon_name)
            .open(app.page == page);
        if let Some(size) = size {
            r = r.trail(text::caption(format_size(size)));
        }
        r.into()
    };
    let cleanup = sizes
        .map(|l| l.cleanup.iter().map(|g| g.size).sum())
        .filter(|&s: &u64| s > 0);
    let dupe_waste = (app.dupes.is_done() && app.dupes.wasted > 0).then_some(app.dupes.wasted);
    let mut pages = vec![
        nav("folder-symbolic", "Overview", Page::Map, None),
        nav("edit-clear-all-symbolic", "Cleanup", Page::Cleanup, cleanup),
        nav(
            "view-sort-descending-symbolic",
            "Largest files",
            Page::Largest,
            None,
        ),
        nav(
            "document-open-recent-symbolic",
            "Old files",
            Page::Old,
            None,
        ),
        nav(
            "edit-copy-symbolic",
            "Duplicates",
            Page::Duplicates,
            dupe_waste,
        ),
        nav("go-up-symbolic", "What grew", Page::Grew, None),
    ];
    if !app.query.is_empty() {
        pages.push(nav(
            "system-search-symbolic",
            "Search results",
            Page::Search,
            None,
        ));
    }
    let disk = app.scan_disk.and_then(|i| app.disks.get(i));
    let foot = disk.map(|d| {
        let used = d.total.saturating_sub(d.free);
        let share = used as f32 / d.total.max(1) as f32;
        container(
            column::with_capacity(3)
                .spacing(sp.space_xxs)
                .push(one_line(text::caption_heading(d.name.as_str())))
                .push(share_bar(share, disk_color(share)))
                .push(text::caption(format!(
                    "{} free of {}",
                    format_size(d.free),
                    format_size(d.total)
                ))),
        )
        .padding(sp.space_xs)
        .class(theme::Container::Card)
        .into()
    });
    sidebar::panel(pages, foot, Length::Fixed(shape::SIDEBAR_W), over)
}

/// About what the chart switch, the up button and the margins take.
const BESIDE_CRUMBS: f32 = 130.0;

/// What a path of these names shows in `room` pixels: how many leading
/// folders are left out, and the names of the rest. The open folder, the
/// last one, stays whole; earlier names are shortened first, then dropped.
fn path_line(names: &[&str], room: f32) -> (usize, Vec<String>) {
    // A character, and what a part takes besides: padding and the arrow.
    const CHAR: f32 = 7.0;
    const PART: f32 = 44.0;
    let Some((open, above)) = names.split_last() else {
        return (0, Vec::new());
    };
    let width = |name: &str| name.chars().count() as f32 * CHAR + PART;
    let total = |skip: usize, max: usize| {
        let earlier = above.iter().skip(skip);
        let earlier: f32 = earlier.map(|n| width(&shortened(n, max))).sum();
        let left_out = if skip > 0 { PART } else { 0.0 };
        earlier + left_out + width(open)
    };
    let mut max = 24;
    while max > 8 && total(0, max) > room {
        max -= 2;
    }
    let mut skip = 0;
    while skip < above.len() && total(skip, max) > room {
        skip += 1;
    }
    let fits = (((room - PART * 2.0) / CHAR) as usize).max(8);
    let mut shown: Vec<String> = above[skip..].iter().map(|n| shortened(n, max)).collect();
    shown.push(shortened(open, fits));
    (skip, shown)
}

pub(crate) fn crumbs(app: &App, room: f32) -> Element<'_, Message> {
    let sp = theme::spacing();
    let all = &app.browse.crumbs;
    let names: Vec<&str> = all.iter().map(|(_, name)| name.as_str()).collect();
    let (skip, shown) = path_line(&names, room);
    let above = app.parent_to_scan();
    let up = button::icon(icon::from_name("go-up-symbolic")).on_press_maybe(if above.is_some() {
        Some(Message::ScanParent)
    } else {
        (all.len() > 1).then_some(Message::Up)
    });
    let hint = if above.is_some() {
        "Scan the folder above"
    } else {
        "Up one folder (Backspace)"
    };
    let mut r = row::with_capacity(2 * shown.len() + 3)
        .align_y(Alignment::Center)
        .push(tip(up, hint))
        .push(widget::space::horizontal().width(sp.space_xxs));
    // The root stays reachable.
    if skip > 0 {
        r = r.push(button::text("…").on_press(Message::Open(ROOT)));
    }
    for (i, ((id, _), name)) in all.iter().skip(skip).zip(shown).enumerate() {
        if i + skip > 0 {
            r = r.push(icon::from_name("go-next-symbolic").size(12));
        }
        let b = button::text(name);
        r = r.push(if i + skip + 1 < all.len() {
            b.on_press(Message::Open(*id))
        } else {
            b
        });
    }
    container(r).padding([sp.space_xxxs, 0]).into()
}

pub(crate) fn chart(app: &App) -> Element<'_, Message> {
    let empty = app.browse.segments.is_empty() && app.zoom_now() == Zoom::NONE;
    if empty && !app.scanning() {
        return match app.browse.folder.as_ref().is_some_and(|f| f.unreadable) {
            true => nothing("changes-prevent-symbolic", "You can't open this folder"),
            false => nothing("folder-symbolic", "This folder is empty"),
        };
    }
    match app.chart_kind {
        ChartKind::Sunburst => canvas(Sunburst {
            browse: &app.browse,
            cache: &app.cache,
            zoom: app.zoom_now(),
            hovered: app.hovered,
            marked: app.marks.ids(),
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into(),
        ChartKind::Treemap => canvas(Treemap {
            browse: &app.browse,
            cache: &app.cache,
            hovered: app.hovered,
            marked: app.marks.ids(),
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into(),
    }
}

/// Two buttons, one per way to draw the folder; the current one is lit.
pub(crate) fn chart_switch(app: &App) -> Element<'_, Message> {
    let sp = theme::spacing();
    let one = |kind, icon_name, label| {
        tip(
            button::icon(icon::from_name(icon_name))
                .class(if app.chart_kind == kind {
                    theme::Button::Standard
                } else {
                    theme::Button::Icon
                })
                .on_press(Message::SetChart(kind)),
            label,
        )
    };
    row::with_capacity(2)
        .spacing(sp.space_xxxs)
        .push(one(ChartKind::Sunburst, "media-optical-symbolic", "Rings"))
        .push(one(ChartKind::Treemap, "view-grid-symbolic", "Blocks"))
        .into()
}

/// What the scan could not see, at the top level only, with the way to see
/// it.
pub(crate) fn unseen(app: &App) -> Option<Element<'_, Message>> {
    let sp = theme::spacing();
    if app.scanning() {
        return None;
    }
    if app.stopped() {
        return Some(
            container(
                row::with_capacity(3)
                    .spacing(sp.space_xs)
                    .align_y(Alignment::Center)
                    .push(icon::from_name("dialog-warning-symbolic").size(16))
                    .push(text::body("Stopped, sizes are incomplete").width(Length::Fill))
                    .push(button::standard("Scan again").on_press(Message::Rescan)),
            )
            .padding([sp.space_xxs, sp.space_xs])
            .class(theme::Container::Card)
            .into(),
        );
    }
    if app.browse.center != ROOT {
        return None;
    }
    let unread = app.walk.as_ref().map_or(0, |w| w.tree().live_errors());
    let hidden = app
        .browse
        .extras
        .iter()
        .find(|e| e.0 == chart::Extra::Hidden)
        .map(|e| e.1);
    let says = match (hidden, unread, app.as_admin) {
        (Some(h), _, true) => format!(
            "{} more is used by the system itself, by snapshots or by files that are still open.",
            format_size(h)
        ),
        (Some(h), _, false) => format!("{} in use that this scan can't see.", format_size(h)),
        (None, 0, _) => return None,
        (None, n, _) => format!(
            "{} couldn't be read.",
            items(n as u64).replace("item", "folder")
        ),
    };
    let mut line = row::with_capacity(3)
        .spacing(sp.space_xs)
        .align_y(Alignment::Center)
        .push(icon::from_name("dialog-information-symbolic").size(16))
        .push(match (hidden, unread) {
            // The first folder that could not be read is one press away.
            (None, 1..) => Element::from(
                container(button::link(says).on_press(Message::ShowUnread)).width(Length::Fill),
            ),
            _ => text::caption(says).width(Length::Fill).into(),
        });
    if !app.as_admin {
        line = line.push(if app.admin_scan {
            button::standard("Scanning…")
        } else {
            button::standard("Scan as administrator").on_press(Message::ScanAsAdmin)
        });
    }
    let body: Element<'_, Message> = if app.admin_scan {
        column::with_capacity(2)
            .spacing(sp.space_xxs)
            .push(line)
            .push(scan_bar(&app.admin_bar))
            .into()
    } else {
        line.into()
    };
    Some(
        container(body)
            .padding([sp.space_xxs, sp.space_xs])
            .class(theme::Container::Card)
            .into(),
    )
}

/// The folder's details and its items. `compact` keeps the details to two
/// lines, so the list has room under a chart.
pub(crate) fn panel(
    app: &App,
    compact: bool,
) -> widget::Container<'_, Message, cosmic::Theme, cosmic::Renderer> {
    let sp = theme::spacing();
    let b = &app.browse;
    let mut col = column::with_capacity(4).spacing(sp.space_xs);
    if let Some(d) = b.selected.as_ref().or(b.folder.as_ref()) {
        col = col.push(if compact {
            compact_details(app, d)
        } else {
            details(app, d)
        });
    }
    let mut rows = column::with_capacity(b.rows.len() + 2);
    // A compact panel is short, so the note scrolls with the rows.
    if let Some(note) = unseen(app) {
        if compact {
            rows = rows.push(note);
        } else {
            col = col.push(note);
        }
    }
    for r in &b.rows {
        rows = rows.push(list_row(app, r));
    }
    if b.rest_count > 0 {
        rows = rows.push(
            container(
                row::with_capacity(2)
                    .push(
                        text::caption(
                            format!("{} more", items(b.rest_count as u64))
                                .replace(" items more", " smaller items"),
                        )
                        .width(Length::Fill),
                    )
                    .push(text::caption(format_size(b.rest_size))),
            )
            .padding([sp.space_xxs, sp.space_s]),
        );
    }
    col = col
        .push(widget::scrollable(rows).height(Length::Fill))
        .push(status(app));
    container(col)
        .padding(sp.space_xs)
        .height(Length::Fill)
        .class(theme::Container::Card)
}

/// The bar of a running scan, with the time left and what the estimate
/// rests on. Moving without a fill when the scan has no expected size.
pub(crate) fn scan_bar(bar: &ScanBar) -> Element<'_, Message> {
    let sp = theme::spacing();
    let line = match bar.fraction {
        Some(f) => widget::progress_bar::determinate_linear(f),
        None => widget::progress_bar::indeterminate_linear(),
    };
    let mut col = column::with_capacity(3)
        .spacing(sp.space_xxxs)
        .push(line.width(Length::Fill));
    if let Some(left) = bar.left_text() {
        col = col.push(text::caption(left));
    }
    if let Some(basis) = bar.basis_text() {
        col = col.push(text::caption(basis));
    }
    col.into()
}

/// "Scanned at 14:05", with the day when that was not today.
fn scanned(at: u64) -> String {
    let now = jiff::Timestamp::now().as_second().max(0) as u64;
    let today = date(at) == date(now);
    let when = local(at, if today { "%H:%M" } else { "%Y-%m-%d %H:%M" });
    when.map_or_else(String::new, |w| format!("Scanned at {w}"))
}

pub(crate) fn status(app: &App) -> Element<'_, Message> {
    let sp = theme::spacing();
    let mut r = row::with_capacity(3)
        .spacing(sp.space_xs)
        .align_y(Alignment::Center);
    let mut bar = None;
    if let Some(p) = app.progress.filter(|_| !app.stopped()) {
        r = r.push(
            text::caption(if p.done {
                scanned(app.scanned_at)
            } else {
                format!("Scanning… {}", items(p.entries))
            })
            .width(Length::Fill),
        );
        if !p.done {
            bar = Some(scan_bar(&app.bar));
        }
    } else {
        r = r.push(widget::space::horizontal().width(Length::Fill));
    }
    // Size on disk is the usual one; only the other is worth saying.
    let r =
        r.push_maybe((app.browse.mode == Mode::Content).then(|| text::caption("Content sizes")));
    match bar {
        Some(bar) => column::with_capacity(2)
            .spacing(sp.space_xxs)
            .push(bar)
            .push(r)
            .into(),
        None => r.into(),
    }
}

pub(crate) fn details<'a>(app: &'a App, d: &'a Details) -> Element<'a, Message> {
    let sp = theme::spacing();
    let size = match d.other_disk {
        true => "Other disk".into(),
        false => format_size(d.size),
    };
    let mut facts = match d.kind {
        NodeKind::Dir => items(d.entries),
        NodeKind::File => "File".into(),
        NodeKind::Symlink => "Link".into(),
    };
    if let Some(date) = date(d.mtime) {
        facts.push_str(&format!(" · changed {date}"));
    }
    let shown = app.thumb.as_ref().filter(|t| t.0 == d.path);
    let mut col = column::with_capacity(6).spacing(sp.space_xxs);
    if let Some((_, handle)) = shown {
        col = col.push(
            mouse_area(
                cosmic::iced::widget::image(handle.clone())
                    .border_radius(corners()[0])
                    .content_fit(cosmic::iced::ContentFit::ScaleDown),
            )
            .interaction(cosmic::iced::mouse::Interaction::Pointer)
            .on_press(Message::Preview),
        );
    }
    let mut col = col
        .push(
            row::with_capacity(2)
                .spacing(sp.space_s)
                .align_y(Alignment::Center)
                .push_maybe(
                    shown
                        .is_none()
                        .then(|| icon::from_name(kind_icon(d.kind)).size(48)),
                )
                .push(
                    column::with_capacity(2)
                        .push(one_line(text::heading(d.name.as_str())))
                        .push(text::title3(size))
                        .width(Length::Fill),
                ),
        )
        .push(one_line(text::caption(d.path.to_string_lossy())))
        .push_maybe((!d.other_disk).then(|| text::caption(facts)));
    if d.unreadable {
        col = col.push(text::caption(
            "Some of this folder can't be read, so it may be larger",
        ));
    }
    if crate::browse::app_data(&d.path, &app.home) {
        col = col.push(text::caption(crate::browse::APP_DATA));
    }
    let actions = actions(app, d);
    container(col.push(actions))
        .padding([sp.space_xxs, sp.space_xxs])
        .into()
}

/// The name, size and actions of an item, without its picture and facts.
pub(crate) fn compact_details<'a>(app: &'a App, d: &'a Details) -> Element<'a, Message> {
    let sp = theme::spacing();
    let head = row::with_capacity(2)
        .spacing(sp.space_s)
        .align_y(Alignment::Center)
        .push(one_line(text::heading(d.name.as_str())).width(Length::Fill))
        .push(text::title4(match d.other_disk {
            true => "Other disk".into(),
            false => format_size(d.size),
        }));
    column::with_capacity(3)
        .spacing(sp.space_xxxs)
        .push(head)
        .push_maybe(
            crate::browse::app_data(&d.path, &app.home)
                .then(|| text::caption(crate::browse::APP_DATA)),
        )
        .push(actions(app, d))
        .into()
}

/// The buttons that act on one item.
fn actions<'a>(app: &'a App, d: &'a Details) -> Element<'a, Message> {
    let sp = theme::spacing();
    let act = |name: &'static str, label: &'static str, m: Message| {
        tip(button::icon(icon::from_name(name)).on_press(m), label)
    };
    let mut actions = row::with_capacity(6).spacing(sp.space_xxxs);
    if d.kind == NodeKind::File {
        actions = actions
            .push(act(
                "document-viewer-symbolic",
                "Preview (Space)",
                Message::Preview,
            ))
            .push(act(
                "document-open-symbolic",
                "Open",
                Message::OpenFile(d.path.clone()),
            ));
    } else {
        actions = actions.push(act(
            "utilities-terminal-symbolic",
            "Open a terminal here",
            Message::Terminal(d.path.clone()),
        ));
    }
    actions = actions
        .push(act(
            "folder-open-symbolic",
            "Show in Files",
            Message::Reveal(d.path.clone()),
        ))
        .push(act(
            "edit-copy-symbolic",
            "Copy the path",
            Message::CopyPath(d.path.clone()),
        ));
    if d.id != ROOT && !d.other_disk {
        actions = actions.push(mark_button(app, d.id));
    }
    actions.into()
}

pub(crate) fn mark_button(app: &App, id: scanner::NodeId) -> Element<'_, Message> {
    if app.marks.has(id) {
        tip(
            button::icon(icon::from_name("list-remove-symbolic")).on_press(Message::Unmark(id)),
            "Deselect",
        )
    } else {
        tip(
            button::icon(icon::from_name("edit-delete-symbolic")).on_press(Message::Mark(id)),
            "Select for deleting (Delete)",
        )
    }
}

/// Text for what is not part of this scan.
fn dimmed(theme: &cosmic::Theme) -> cosmic::iced::widget::text::Style {
    cosmic::iced::widget::text::Style {
        color: Some(theme.cosmic().palette.neutral_6.into()),
        ..Default::default()
    }
}

pub(crate) fn list_row<'a>(app: &'a App, r: &'a Row) -> Element<'a, Message> {
    let sp = theme::spacing();
    let selected = app.browse.selected.as_ref().is_some_and(|d| d.id == r.id);
    let hovered = app.hovered == Some(r.id);
    let marked = app.marks.has(r.id);
    let name = one_line(text::body(r.name.as_str())).width(Length::Fill);
    let size = match r.other_disk {
        true => text::body("Other disk").class(theme::Text::Custom(dimmed)),
        false => text::body(format_size(r.size)),
    };
    let mut line = row::with_capacity(5)
        .spacing(sp.space_xs)
        .align_y(Alignment::Center)
        .push(match r.other_disk {
            true => Element::from(icon::from_name("drive-harddisk-symbolic").size(10)),
            false => swatch(r.color, r.kind == NodeKind::Dir),
        })
        .push(name);
    if r.unreadable {
        line = line.push(icon::from_name("changes-prevent-symbolic").size(14));
    }
    if marked {
        line = line.push(icon::from_name("edit-delete-symbolic").size(14));
    }
    line = line.push(size);
    line = line.push(if r.kind == NodeKind::Dir {
        Element::from(icon::from_name("go-next-symbolic").size(12))
    } else {
        widget::space::horizontal().width(12).into()
    });
    let body = column::with_capacity(3)
        .spacing(sp.space_xxxs)
        .push(line)
        .push_maybe(r.links.map(text::caption))
        .push_maybe((!r.other_disk).then(|| share_bar(r.share, r.color)));
    let cell = button::custom(body)
        .padding([sp.space_xxs, sp.space_xs])
        .width(Length::Fill)
        .class(theme::Button::ListItem(corners()))
        .selected(selected || hovered)
        .on_press(Message::Press(r.id));
    let area = mouse_area(cell)
        .on_enter(Message::Hover(Some(r.id)))
        .on_exit(Message::Hover(None));
    with_menu(app, r.id, r.other_disk, area)
}

#[cfg(test)]
mod tests {
    use super::path_line;

    #[test]
    fn the_open_folder_stays_whole_while_earlier_ones_give_way() {
        let names = [
            "alex",
            "Documents",
            "Quarterly planning material",
            "Scanned receipts and notes",
        ];
        let (skip, shown) = path_line(&names, 2000.0);
        assert_eq!((skip, shown.len()), (0, 4));
        assert_eq!(shown[3], names[3]);
        let (skip, shown) = path_line(&names, 560.0);
        assert_eq!(skip, 0);
        assert_eq!(shown[3], names[3]);
        assert!(shown[2].ends_with('…'), "{shown:?}");
        let (skip, shown) = path_line(&names, 300.0);
        assert_eq!((skip, shown), (3, vec![names[3].to_string()]));
    }
}
