//! The two drawers: About and Keyboard shortcuts.

use super::*;
use crate::app::Drawer;
use crate::keys::{GROUPS, KEYS};
use cosmic::widget::about::About;
use cosmic::widget::settings;
use cosmic_ext_parts::drawer;
use cosmic_ext_parts::feedback::feedback_link;

const REPOSITORY: &str = "https://github.com/prestonbrown/cosmic-ext-deepspace";

pub(crate) fn info() -> About {
    About::default()
        .name(crate::APP_NAME)
        .icon(icon::from_name(crate::APP_ID))
        .version(env!("CARGO_PKG_VERSION"))
        .author("Preston Brown")
        .comments("Disk usage viewer for the COSMIC™ desktop")
        .license("GPL-3.0-or-later")
        .license_url("https://spdx.org/licenses/GPL-3.0-or-later")
        .links([
            ("Source code", REPOSITORY.to_string()),
            (
                "Send feedback",
                feedback_link("deepspace", env!("CARGO_PKG_VERSION")),
            ),
        ])
}

fn shortcuts<'a>() -> Element<'a, Message> {
    let sections = GROUPS.map(|group| {
        let keys = KEYS.iter().filter(|b| b.group == group);
        keys.fold(settings::section().title(group), |section, b| {
            section.add(settings::item(b.label, text::body(b.shown)))
        })
        .into()
    });
    settings::view_column(sections.into()).into()
}

pub(crate) fn drawer(app: &App, which: Drawer) -> drawer::Drawer<'_, Message> {
    match which {
        Drawer::About => drawer::drawer(
            widget::about(&app.about, |url| Message::OpenLink(url.to_string())),
            "Close",
            Message::CloseDrawer,
        ),
        Drawer::Shortcuts => {
            drawer::drawer(shortcuts(), "Close", Message::CloseDrawer).title("Keyboard shortcuts")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::info;
    use crate::app::{App, Drawer, Flags, Message};
    use crate::keys::Shortcut;
    use cosmic::app::Core;
    use cosmic::Application;
    use cosmic_ext_parts::search::Form;

    fn app() -> App {
        App::init(Core::default(), Flags { path: None }).0
    }

    #[test]
    fn the_entry_opens_the_drawer_and_closes_it() {
        let mut app = app();
        assert!(app.drawer.is_none());
        let _ = app.update(Message::Menu(super::super::MenuAction::About));
        assert!(app.drawer.is_some());
        let _ = app.update(Message::Drawer(Drawer::About));
        assert!(app.drawer.is_none());
    }

    #[test]
    fn one_drawer_replaces_the_other_and_escape_closes_it() {
        let mut app = app();
        let _ = app.update(Message::Drawer(Drawer::About));
        let _ = app.update(Message::Key(Shortcut::Shortcuts));
        assert!(app.drawer.is_some());
        assert_eq!(app.drawer, Some(Drawer::Shortcuts));
        let _ = app.on_escape();
        assert!(app.drawer.is_none());
    }

    #[test]
    fn escape_in_the_search_box_clears_it_and_closes_the_narrow_one() {
        let mut app = app();
        app.walk = Some(walk());
        app.window_w = 460.0;
        let _ = app.update(Message::OpenSearch);
        let _ = app.update(Message::Search("a".into()));
        let _ = app.update(Message::SearchEscape);
        assert!(app.query.is_empty());
        assert_eq!(app.search_form(), Some(Form::Button));
    }

    fn walk() -> std::sync::Arc<scanner::Walk> {
        let dir = tempfile::tempdir().unwrap();
        let walk = scanner::Walk::start(dir.path(), scanner::WalkOptions::default()).unwrap();
        while !walk.progress().done {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        std::sync::Arc::new(walk)
    }

    #[test]
    fn shows_the_version_in_cargo_toml() {
        let manifest = include_str!("../../../../Cargo.toml");
        let version = manifest
            .lines()
            .find_map(|l| l.strip_prefix("version = \""))
            .and_then(|l| l.strip_suffix('"'))
            .expect("the workspace manifest names a version");
        let shown = format!("{:?}", info());
        assert!(
            shown.contains(&format!("version: Some(\"{version}\")")),
            "{shown}"
        );
    }
}
