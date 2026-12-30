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
        .comments(fl!("about-comments"))
        .license("GPL-3.0-or-later")
        .license_url("https://spdx.org/licenses/GPL-3.0-or-later")
        .links([
            (fl!("source-code"), REPOSITORY.to_string()),
            (
                fl!("send-feedback"),
                feedback_link("deepspace", env!("CARGO_PKG_VERSION")),
            ),
        ])
}

fn shortcuts<'a>() -> Element<'a, Message> {
    let sections = GROUPS.map(|group| {
        let keys = KEYS.iter().filter(|b| b.group == group);
        keys.fold(settings::section().title(group.title()), |section, b| {
            section.add(settings::item((b.label)(), text::body((b.shown)())))
        })
        .into()
    });
    settings::view_column(sections.into()).into()
}

pub(crate) fn drawer(app: &App, which: Drawer) -> drawer::Drawer<'_, Message> {
    match which {
        Drawer::About => drawer::drawer(
            widget::about(&app.about, |url| Message::OpenLink(url.to_string())),
            fl!("close"),
            Message::CloseDrawer,
        ),
        Drawer::Shortcuts => drawer::drawer(shortcuts(), fl!("close"), Message::CloseDrawer)
            .title(fl!("keyboard-shortcuts")),
    }
}
