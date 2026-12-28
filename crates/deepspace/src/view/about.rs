//! The two drawers: About and Keyboard shortcuts.

use super::*;
use crate::app::Drawer;
use crate::keys::{GROUPS, KEYS};
use cosmic::widget::about::About;
use cosmic::widget::settings;
use cosmic_ext_parts::drawer;
use cosmic_ext_parts::feedback::feedback_link;

const REPOSITORY: &str = "https://github.com/kuiperbelt-dev/cosmic-ext-deepspace";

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
