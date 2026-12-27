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

fn entry(label: &str, on: bool, action: MenuAction) -> Item<MenuAction, String> {
    if on {
        Item::Button(label.into(), None, action)
    } else {
        Item::ButtonDisabled(label.into(), None, action)
    }
}

fn check(label: &str, on: bool, action: MenuAction) -> Item<MenuAction, String> {
    Item::CheckBox(label.into(), None, on, action)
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
        entry("Open", true, MenuAction::OpenItem),
        entry("Show in Files", true, MenuAction::Reveal),
        entry("Copy the path", true, MenuAction::CopyPath),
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
fn mark_label(marked: bool) -> &'static str {
    match marked {
        true => "Deselect",
        false => "Select for deleting",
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
        entry("Open folder…", true, A::OpenFolder),
        entry("Disks and folders", walk, A::StartPage),
        if scanning {
            entry("Stop the scan", true, A::StopScan)
        } else {
            entry("Scan again", walk, A::Rescan)
        },
        Item::Divider,
        entry("Quit", true, A::Quit),
    ];
    let edit = vec![
        entry("Undo", app.can_undo(), A::Undo),
        Item::Divider,
        entry("Search…", app.search_form().is_some(), A::Search),
        Item::Divider,
        entry("Preview", file_chosen, A::Preview),
        entry("Open", file_chosen, A::OpenFile),
        entry("Show in Files", shown.is_some(), A::Reveal),
        entry("Copy the path", shown.is_some(), A::CopyPath),
        entry(mark_label(marked), markable.is_some(), A::Mark),
    ];
    let kind = app.chart_kind;
    let mode = app.browse.mode;
    let view = vec![
        check("Rings", kind == ChartKind::Sunburst, A::Rings),
        check("Treemap", kind == ChartKind::Treemap, A::Treemap),
        Item::Divider,
        check("Size on disk", mode == Mode::OnDisk, A::OnDisk),
        check("Content size", mode == Mode::Content, A::Content),
        Item::Divider,
        if walk {
            check("Show sidebar", app.sidebar_open, A::Sidebar)
        } else {
            entry("Show sidebar", false, A::Sidebar)
        },
        Item::Divider,
        entry("Keyboard shortcuts…", true, A::Shortcuts),
        Item::Divider,
        Item::Button(format!("About {}…", crate::APP_NAME), None, A::About),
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
                ("File".to_string(), file),
                ("Edit".to_string(), edit),
                ("View".to_string(), view),
            ],
        );
    // The bar is known by name, and with a scan the header has buttons on both sides of it.
    alone(bar)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menus_show_the_keys_the_window_answers() {
        let mut shown: Vec<String> = SHOWN.keys().map(ToString::to_string).collect();
        shown.sort();
        assert_eq!(
            shown,
            ["Ctrl + ?", "Ctrl + F", "Ctrl + O", "Ctrl + Q", "Ctrl + Z", "Delete", "Space"]
        );
    }
}
