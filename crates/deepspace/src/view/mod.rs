//! The widgets, built from the app's state.

use crate::app::{App, Message, Page};
use crate::browse::{Details, Mode, Row};
use crate::chart;
use crate::chart::Zoom;
use crate::color::{self, Rgb};
use crate::lists::{self, FileRow};
use crate::prefs::ChartKind;
use crate::review::{Review, Stage};
use crate::scanbar::ScanBar;
use crate::shape::{self, Sidebar};
use crate::sunburst::Sunburst;
use crate::treemap_view::Treemap;
use cosmic::iced::advanced::text::{Ellipsize, EllipsizeHeightLimit};
use cosmic::iced::core::text::Wrapping;
use cosmic::iced::widget::{canvas, container::Style as BoxStyle};
use cosmic::iced::{Alignment, Background, Border, Color, Length};
use cosmic::widget::{self, button, column, container, icon, mouse_area, row, text, tooltip};
use cosmic::{theme, Element};
use cosmic_ext_parts::{empty, search, sidebar};
use scanner::Removal;
use scanner::{format_size, Disk, NodeKind, ROOT};
use std::path::{Path, PathBuf};

mod about;
mod dialog;
mod duplicates;
mod finder;
mod map;
mod menu;
mod start;

pub(crate) use about::{drawer, info as about_info};
pub use dialog::review;
pub(crate) use dialog::DIALOG_MAIN;
use dialog::*;
use duplicates::*;
pub(crate) use finder::listed;
use finder::*;
pub(crate) use map::sidebar;
use map::*;
use menu::menu_bar;
use menu::with_menu;
pub use menu::MenuAction;
use start::*;

pub(crate) const PANEL_W: f32 = 340.0;
pub(crate) const PLACES_W: f32 = 420.0;
/// Below this page width the list goes under the chart, and the details
/// under a list.
pub(crate) const SIDE_BY_SIDE: f32 = 760.0;
/// Below this page height a narrow Overview leaves out its chart.
pub(crate) const CHART_AND_LIST: f32 = 420.0;
/// Below this page width the cleanup groups become a menu.
pub(crate) const GROUPS_BESIDE: f32 = 720.0;

/// Whether a page of this size has room for its chart above its list.
pub(crate) fn room_for_chart(size: cosmic::iced::Size) -> bool {
    size.width >= 500.0 && size.height >= 580.0
}

pub(crate) fn one_line<'a>(t: widget::Text<'a, cosmic::Theme>) -> widget::Text<'a, cosmic::Theme> {
    t.wrapping(Wrapping::None)
        .ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1)))
}

/// "1 item", "4,279,355 items".
pub(crate) fn items(n: u64) -> String {
    if n == 1 {
        "1 item".into()
    } else {
        format!("{} items", thousands(n))
    }
}

pub(crate) fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

// ---- header

/// Below this window width the header has no room for the way back to the start page; the File menu has it.
const HOME_BUTTON: f32 = 650.0;

/// The header is 32 px high at every density, which a stock icon button's padding overflows at spacious.
fn header_icon<'a>(name: &'static str) -> button::IconButton<'a, Message> {
    button::icon(icon::from_name(name)).padding(theme::spacing().space_xxs.min(8))
}

pub(crate) fn header_start(app: &App) -> Vec<Element<'_, Message>> {
    let mut v = Vec::with_capacity(3);
    if app.walk.is_some() {
        v.push(
            widget::nav_bar_toggle()
                .active(app.shape().sidebar != Sidebar::Hidden)
                .on_toggle(Message::ToggleSidebar)
                .into(),
        );
    }
    v.push(menu_bar(app));
    if app.walk.is_some() && app.window_w >= HOME_BUTTON {
        v.push(tip(
            header_icon("go-home-symbolic").on_press(Message::ShowStart),
            "Choose another folder",
        ));
    }
    v
}

fn search_box(app: &App, form: search::Form) -> Element<'_, Message> {
    search::field(
        form,
        app.search_id.clone(),
        "Search files".into(),
        app.query.as_str(),
        Message::Search,
        Message::CloseSearch,
    )
}

pub(crate) fn header_center(app: &App) -> Vec<Element<'_, Message>> {
    match app.search_form() {
        Some(form @ search::Form::Header(_)) => vec![search_box(app, form)],
        _ => Vec::new(),
    }
}

pub(crate) fn header_end(app: &App) -> Vec<Element<'_, Message>> {
    let mut v = Vec::with_capacity(2);
    if matches!(
        app.search_form(),
        Some(search::Form::Button | search::Form::Line)
    ) {
        v.push(search::magnifier(
            "Search (Ctrl+F)".into(),
            Message::OpenSearch,
        ));
    }
    if app.walk.is_some() {
        v.push(if app.scanning() {
            tip(
                header_icon("process-stop-symbolic").on_press(Message::StopScan),
                "Stop the scan",
            )
        } else {
            tip(
                header_icon("view-refresh-symbolic").on_press(Message::Rescan),
                "Scan again",
            )
        });
    }
    v
}

pub(crate) fn tip<'a>(
    content: impl Into<Element<'a, Message>>,
    label: &'a str,
) -> Element<'a, Message> {
    tooltip(content, text::caption(label), tooltip::Position::Bottom).into()
}

// ---- pages

/// The page list and the page. The page keeps its place among the widgets however the list is shown.
pub(crate) fn window(app: &App) -> Element<'_, Message> {
    let at = app.shape().sidebar;
    let side: Element<'_, Message> = match at {
        Sidebar::Beside => side_panel(app, false),
        _ => widget::space::horizontal().width(Length::Shrink).into(),
    };
    let base = row::with_capacity(2)
        .push(side)
        .push(container(page(app)).width(Length::Fill));
    let mut layers = cosmic::iced::widget::stack![base]
        .width(Length::Fill)
        .height(Length::Fill);
    if at == Sidebar::Over {
        let outside = mouse_area(
            widget::space::horizontal()
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(Message::ToggleSidebar);
        layers = layers.push(cosmic::iced::widget::opaque(
            row::with_capacity(2)
                .push(side_panel(app, true))
                .push(outside),
        ));
    }
    layers.into()
}

fn side_panel(app: &App, over: bool) -> Element<'_, Message> {
    container(sidebar(app, over))
        .padding(cosmic::iced::Padding {
            top: 0.0,
            right: if over { 0.0 } else { shape::MARGIN },
            bottom: shape::MARGIN,
            left: 0.0,
        })
        .into()
}

fn page(app: &App) -> Element<'_, Message> {
    let body = if app.walk.is_some() {
        browse(app)
    } else {
        start(app)
    };
    let mut col = column::with_capacity(5);
    if let Some(form @ search::Form::Line) = app.search_form() {
        let sp = theme::spacing();
        col = col.push(container(search_box(app, form)).padding([0, 0, sp.space_xs, 0]));
    }
    col = col.push(body);
    if let Some(note) = &app.note {
        col = col.push(note_bar(note));
    }
    if !app.marks.is_empty() {
        col = col.push(review_bar(app));
    }
    // The toolkit puts a message at the foot of the window: keep the bars above it.
    let bars = app.note.is_some() || !app.marks.is_empty();
    if let Some(lines) = app.toast_lines.filter(|_| bars) {
        let height = f32::from(theme::spacing().space_xl) + 20.0 * f32::from(lines);
        col = col.push(widget::space::vertical().height(Length::Fixed(height)));
    }
    col.height(Length::Fill).into()
}

/// A check box that takes clicks on a place as high as a button and no narrower than 24, also
/// beside its mark. Without `on_press` it takes none.
pub(crate) fn check_place<'a>(
    check: impl Into<Element<'a, Message>>,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let height = f32::from(theme::spacing().space_l.max(24));
    let place = container(check)
        .center_x(Length::Fixed(24.0))
        .center_y(Length::Fixed(height));
    match on_press {
        Some(message) => mouse_area(place).on_press(message).into(),
        None => place.into(),
    }
}

/// Selects the item for deleting, or takes it off.
pub(crate) fn marking(id: scanner::tree::NodeId, on: bool) -> Message {
    if on {
        Message::Mark(id)
    } else {
        Message::Unmark(id)
    }
}

/// The corners of rows and cards, as the desktop's theme has them.
pub(crate) fn corners() -> [f32; 4] {
    theme::active().cosmic().radius_s()
}

/// A page with nothing to list.
pub(crate) fn nothing<'a>(
    icon_name: &'static str,
    title: impl Into<String>,
) -> Element<'a, Message> {
    empty::page(icon_name, title).view()
}

pub(crate) fn note_bar(note: &str) -> Element<'_, Message> {
    let sp = theme::spacing();
    container(
        row::with_capacity(2)
            .align_y(Alignment::Center)
            .spacing(sp.space_xs)
            .push(text::body(note).width(Length::Fill))
            .push(
                button::icon(icon::from_name("window-close-symbolic"))
                    .on_press(Message::Note(None)),
            ),
    )
    .padding([sp.space_xxs, sp.space_s])
    .class(theme::Container::Card)
    .into()
}

/// At most `max` characters, with the cut marked.
pub(crate) fn shortened(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.into();
    }
    s.chars().take(max - 1).chain(['…']).collect()
}

pub(crate) fn kind_icon(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Dir => "folder",
        NodeKind::File => "text-x-generic",
        NodeKind::Symlink => "emblem-symbolic-link",
    }
}

pub(crate) fn filled<'a>(color: Color, radius: f32) -> theme::Container<'a> {
    theme::Container::custom(move |_| BoxStyle {
        background: Some(Background::Color(color)),
        border: Border {
            radius: radius.into(),
            ..Border::default()
        },
        ..BoxStyle::default()
    })
}

/// A round mark for folders, a square one for files.
pub(crate) fn swatch<'a>(c: Rgb, round: bool) -> Element<'a, Message> {
    container(widget::space::horizontal().width(10))
        .width(10)
        .height(10)
        .class(filled(c.into(), if round { 5.0 } else { 2.0 }))
        .into()
}

pub(crate) fn share_bar<'a>(share: f32, c: Rgb) -> Element<'a, Message> {
    let part = (share * 1000.0).round().clamp(1.0, 1000.0) as u16;
    let bar = |w: u16, color: Color| {
        container(widget::space::horizontal().width(Length::Fill))
            .width(Length::FillPortion(w))
            .height(3)
            .class(filled(color, 1.5))
    };
    let mut r = row::with_capacity(2).push(bar(part, c.into()));
    if part < 1000 {
        r = r.push(bar(
            1000 - part,
            Color {
                a: 0.15,
                ..color::SMALLER_ITEMS.into()
            },
        ));
    }
    r.width(Length::Fill).into()
}

/// The day of a time in seconds since 1970, as 2026-12-20.
pub(crate) fn date(secs: u64) -> Option<String> {
    local(secs, "%Y-%m-%d")
}

pub(crate) fn date_time(secs: u64) -> Option<String> {
    local(secs, "%Y-%m-%d %H:%M")
}

pub(crate) fn local(secs: u64, format: &str) -> Option<String> {
    let t = jiff::Timestamp::from_second(i64::try_from(secs).ok()?).ok()?;
    (secs > 0).then(|| {
        t.to_zoned(jiff::tz::TimeZone::system())
            .strftime(format)
            .to_string()
    })
}

/// A folder under the snapshot cutoff is stored as 0.
pub(crate) fn kept_size(size: u64) -> String {
    if size == 0 {
        format!("under {}", format_size(scanner::history::MIN_FOLDER_BYTES))
    } else {
        format_size(size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Flags;
    use cosmic::app::Core;
    use cosmic::{Application, ApplicationExt};
    use cosmic_ext_parts::named::screen::Screen;
    use std::sync::Arc;

    /// The app on its start page.
    pub(super) fn app() -> App {
        App::init(Core::default(), Flags { path: None }).0
    }

    /// A finished scan of an empty folder.
    pub(super) fn walk() -> Arc<scanner::Walk> {
        let dir = tempfile::tempdir().unwrap();
        let walk = scanner::Walk::start(dir.path(), scanner::WalkOptions::default()).unwrap();
        while !walk.progress().done {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Arc::new(walk)
    }

    #[test]
    fn the_window_shows_a_scan_after_the_start_page_and_the_start_page_after_a_scan() {
        let walk = walk();
        for width in [460.0, 640.0, 900.0, 1100.0, 1600.0] {
            let mut app = app();
            let mut screen = Screen::new(width, 780.0);
            app.window_w = width;
            for shown in [None, Some(&walk), Some(&walk), None, None] {
                app.walk = shown.cloned();
                screen.show(app.view_main(), None);
            }
        }
    }
}
