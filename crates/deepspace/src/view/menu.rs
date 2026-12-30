//! The menu bar: File, Edit and View, with the key of each entry.

use super::*;
use crate::keys::{Shortcut, KEYS};
use cosmic::iced::keyboard::Key;
use cosmic::widget::menu::key_bind::Modifier;
use cosmic::widget::menu::{self, Item, ItemHeight, ItemWidth, KeyBind};
use cosmic_ext_parts::named::alone;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    OpenFolder,
    StartPage,
    Rescan,
    StopScan,
    Quit,
    Undo,
    Search,
    Preview,
    /// Open the selected folder, or the selected file in its app.
    OpenItem,
    OpenFile,
    Reveal,
    CopyPath,
    Mark,
    Rings,
    Treemap,
    OnDisk,
    Content,
    Sidebar,
    Shortcuts,
    About,
}

impl menu::Action for MenuAction {
    type Message = Message;

    fn message(&self) -> Message {
        Message::Menu(*self)
    }
}

/// The key each entry shows, taken from the keys the window answers.
static SHOWN: LazyLock<HashMap<KeyBind, MenuAction>> = LazyLock::new(|| {
    let bind = |modifiers: &[Modifier], key: Key| KeyBind {
        modifiers: modifiers.to_vec(),
        key,
    };
    let ch = |c: &str| Key::Character(c.into());
    let mut shown = HashMap::new();
    for b in KEYS {
        let (action, key) = match b.shortcut {
            Shortcut::OpenFolder => (MenuAction::OpenFolder, bind(&[Modifier::Ctrl], ch("o"))),
            Shortcut::Quit => (MenuAction::Quit, bind(&[Modifier::Ctrl], ch("q"))),
            Shortcut::Undo => (MenuAction::Undo, bind(&[Modifier::Ctrl], ch("z"))),
            Shortcut::Search => (MenuAction::Search, bind(&[Modifier::Ctrl], ch("f"))),
            Shortcut::Preview => (MenuAction::Preview, bind(&[], ch(" "))),
            Shortcut::Mark => (
                MenuAction::Mark,
                bind(&[], Key::Named(cosmic::iced::keyboard::key::Named::Delete)),
            ),
            Shortcut::Shortcuts => (MenuAction::Shortcuts, bind(&[Modifier::Ctrl], ch("?"))),
            _ => continue,
        };
        shown.insert(key, action);
    }
    shown
});

fn entry(label: String, on: bool, action: MenuAction) -> Item<MenuAction, String> {
    if on {
        Item::Button(label, None, action)
    } else {
        Item::ButtonDisabled(label, None, action)
    }
}

fn check(label: String, on: bool, action: MenuAction) -> Item<MenuAction, String> {
    Item::CheckBox(label, None, on, action)
}

/// `row` with the menu of item `id`, which a right press selects first.
/// Nothing of another disk can be picked for deleting.
pub(crate) fn with_menu<'a>(
    app: &'a App,
    id: scanner::NodeId,
    other_disk: bool,
    row: cosmic::iced::widget::MouseArea<'a, Message, cosmic::Theme, cosmic::Renderer>,
) -> Element<'a, Message> {
    let marked = app.marks.has(id);
    let items = vec![
        entry(fl!("open"), true, MenuAction::OpenItem),
        entry(fl!("show-in-files"), true, MenuAction::Reveal),
        entry(fl!("copy-path"), true, MenuAction::CopyPath),
        Item::Divider,
        entry(mark_label(marked), !other_disk, MenuAction::Mark),
    ];
    widget::context_menu(
        row.on_right_press(Message::Select(id)),
        Some(menu::items(&SHOWN, items)),
    )
    .on_surface_action(Message::Surface)
    .into()
}

/// What the entry that picks an item for deleting, or lets it go, says.
fn mark_label(marked: bool) -> String {
    match marked {
        true => fl!("deselect"),
        false => fl!("select-for-deleting"),
    }
}

pub(crate) fn menu_bar(app: &App) -> Element<'_, Message> {
    use MenuAction as A;
    let walk = app.walk.is_some();
    let scanning = app.scanning();
    let chosen = app.browse.selected.as_ref().filter(|_| walk);
    let file_chosen = chosen.is_some_and(|d| d.kind == NodeKind::File);
    let markable = chosen.filter(|d| d.id != ROOT);
    // With no row selected these act on the open folder, as the panel does.
    let shown = chosen.or(app.browse.folder.as_ref().filter(|_| walk));
    let marked = markable.is_some_and(|d| app.marks.has(d.id));

    let file = vec![
        entry(fl!("menu-open-folder"), true, A::OpenFolder),
        entry(fl!("menu-disks-and-folders"), walk, A::StartPage),
        if scanning {
            entry(fl!("stop-scan-tip"), true, A::StopScan)
        } else {
            entry(fl!("scan-again"), walk, A::Rescan)
        },
        Item::Divider,
        entry(fl!("quit"), true, A::Quit),
    ];
    let edit = vec![
        entry(fl!("undo"), app.can_undo(), A::Undo),
        Item::Divider,
        entry(fl!("menu-search"), app.search_form().is_some(), A::Search),
        Item::Divider,
        entry(fl!("preview"), file_chosen, A::Preview),
        entry(fl!("open"), file_chosen, A::OpenFile),
        entry(fl!("show-in-files"), shown.is_some(), A::Reveal),
        entry(fl!("copy-path"), shown.is_some(), A::CopyPath),
        entry(mark_label(marked), markable.is_some(), A::Mark),
    ];
    let kind = app.chart_kind;
    let mode = app.browse.mode;
    let view = vec![
        check(fl!("rings"), kind == ChartKind::Sunburst, A::Rings),
        check(fl!("blocks"), kind == ChartKind::Treemap, A::Treemap),
        Item::Divider,
        check(fl!("size-on-disk"), mode == Mode::OnDisk, A::OnDisk),
        check(fl!("content-size"), mode == Mode::Content, A::Content),
        Item::Divider,
        if walk {
            check(fl!("show-sidebar"), app.sidebar_open, A::Sidebar)
        } else {
            entry(fl!("show-sidebar"), false, A::Sidebar)
        },
        Item::Divider,
        entry(fl!("menu-shortcuts"), true, A::Shortcuts),
        Item::Divider,
        Item::Button(fl!("menu-about", name = crate::APP_NAME), None, A::About),
    ];
    let bar = widget::responsive_menu_bar()
        .item_height(ItemHeight::Dynamic(40))
        .item_width(ItemWidth::Uniform(300))
        .into_element(
            app.core_ref(),
            &SHOWN,
            app.menus.id(),
            Message::Surface,
            vec![
                (fl!("menu-file"), file),
                (fl!("menu-edit"), edit),
                (fl!("menu-view"), view),
            ],
        );
    // The bar is known by name, and with a scan the header has buttons on both sides of it.
    alone(bar)
}
