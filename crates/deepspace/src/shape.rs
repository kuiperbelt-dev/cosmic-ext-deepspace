//! What a window of some width holds: the page list, the page and the drawer.

use cosmic_ext_parts::drawer;

/// Below this width the page list lies over the page.
pub const FOLD: f32 = 650.0;
/// Below this width the page list starts closed.
pub const WITH_SIDEBAR: f32 = 980.0;
pub const SIDEBAR_W: f32 = 220.0;
/// The narrowest page beside which a drawer or the page list may stand.
pub const CONTENT: f32 = 420.0;
/// The margin around the page list.
pub const MARGIN: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sidebar {
    Hidden,
    Beside,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub sidebar: Sidebar,
    pub drawer: drawer::Place,
}

/// `open`: the page list is asked for. `drawer_open`: a drawer is.
pub fn shape(width: f32, open: bool, drawer_open: bool) -> Shape {
    let beside = open && width >= FOLD;
    let with_list = CONTENT + if beside { SIDEBAR_W + MARGIN } else { 0.0 };
    let holds = |needs| matches!(drawer::place(width, needs), drawer::Place::Beside(_));
    // The page list leaves while that is what lets a drawer stand beside the page.
    let yields = drawer_open && beside && !holds(with_list) && holds(CONTENT);
    let sidebar = match () {
        () if !open || yields => Sidebar::Hidden,
        () if beside => Sidebar::Beside,
        () => Sidebar::Over,
    };
    let needs = if sidebar == Sidebar::Beside {
        with_list
    } else {
        CONTENT
    };
    Shape {
        sidebar,
        drawer: drawer::place(width, needs),
    }
}
