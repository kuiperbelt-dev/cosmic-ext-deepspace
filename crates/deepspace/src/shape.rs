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

#[cfg(test)]
mod tests {
    use super::*;
    use drawer::Place::{Beside, Over};

    fn is(width: f32, open: bool, drawer_open: bool) -> (Sidebar, bool) {
        let s = shape(width, open, drawer_open);
        (s.sidebar, matches!(s.drawer, Beside(_)))
    }

    #[test]
    fn the_page_list_is_beside_the_page_from_650_and_over_it_below() {
        assert_eq!(is(650.0, true, false).0, Sidebar::Beside);
        assert_eq!(is(649.0, true, false).0, Sidebar::Over);
        assert_eq!(is(1100.0, false, false).0, Sidebar::Hidden);
    }

    #[test]
    fn the_page_list_makes_room_for_a_drawer_only_when_that_is_enough() {
        // 220 + 8 + 420 + 8 + 344 = 1000.
        assert_eq!(is(1000.0, true, true), (Sidebar::Beside, true));
        assert_eq!(is(999.0, true, true), (Sidebar::Hidden, true));
        // 420 + 8 + 344 = 772.
        assert_eq!(is(772.0, true, true), (Sidebar::Hidden, true));
        assert_eq!(is(771.0, true, true), (Sidebar::Beside, false));
        assert_eq!(shape(460.0, false, true).drawer, Over(344.0));
    }
}
