//! The keys the window answers to. The handler and the Keyboard shortcuts
//! drawer both read [`KEYS`].

use cosmic::iced::keyboard::{key::Named, Key, Modifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcut {
    Next,
    Previous,
    Open,
    Up,
    Preview,
    Mark,
    /// Open or close the drawer that lists these keys.
    Shortcuts,
    /// libcosmic sends this one to the app's escape handler itself.
    Escape,
    OpenFolder,
    Undo,
    /// libcosmic sends this one to the app's search handler itself.
    Search,
    Close,
    Quit,
}

/// The modifiers a chord is pressed with.
#[derive(Clone, Copy)]
pub enum Held {
    /// No Ctrl, Alt or Super.
    Plain,
    Alt,
    Ctrl,
    CtrlShift,
}

#[derive(Clone, Copy)]
pub enum Press {
    Named(Named),
    Char(&'static str),
}

pub struct Binding {
    pub shortcut: Shortcut,
    pub group: Group,
    pub label: fn() -> String,
    /// The keys as the drawer writes them.
    pub shown: fn() -> String,
    pub chords: &'static [(Held, Press)],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Move,
    Item,
    Window,
}

impl Group {
    pub fn title(self) -> String {
        match self {
            Group::Move => fl!("keys-move"),
            Group::Item => fl!("keys-item"),
            Group::Window => fl!("keys-window"),
        }
    }
}

pub const GROUPS: [Group; 3] = [Group::Move, Group::Item, Group::Window];

pub const KEYS: &[Binding] = &[
    Binding {
        shortcut: Shortcut::Previous,
        group: Group::Move,
        label: || fl!("key-previous"),
        shown: || "↑".into(),
        chords: &[(Held::Plain, Press::Named(Named::ArrowUp))],
    },
    Binding {
        shortcut: Shortcut::Next,
        group: Group::Move,
        label: || fl!("key-next"),
        shown: || "↓".into(),
        chords: &[(Held::Plain, Press::Named(Named::ArrowDown))],
    },
    Binding {
        shortcut: Shortcut::Open,
        group: Group::Move,
        label: || fl!("key-open"),
        shown: || fl!("shown-open"),
        chords: &[
            (Held::Plain, Press::Named(Named::Enter)),
            (Held::Plain, Press::Named(Named::ArrowRight)),
        ],
    },
    Binding {
        shortcut: Shortcut::Up,
        group: Group::Move,
        label: || fl!("key-up"),
        shown: || fl!("shown-up"),
        chords: &[
            (Held::Plain, Press::Named(Named::Backspace)),
            (Held::Plain, Press::Named(Named::ArrowLeft)),
            (Held::Alt, Press::Named(Named::ArrowUp)),
        ],
    },
    Binding {
        shortcut: Shortcut::Preview,
        group: Group::Item,
        label: || fl!("preview"),
        shown: || fl!("shown-space"),
        chords: &[(Held::Plain, Press::Char(" "))],
    },
    Binding {
        shortcut: Shortcut::Mark,
        group: Group::Item,
        label: || fl!("key-mark"),
        shown: || fl!("shown-delete"),
        chords: &[(Held::Plain, Press::Named(Named::Delete))],
    },
    Binding {
        shortcut: Shortcut::OpenFolder,
        group: Group::Window,
        label: || fl!("key-open-folder"),
        shown: || "Ctrl+O".into(),
        chords: &[(Held::Ctrl, Press::Char("o"))],
    },
    Binding {
        shortcut: Shortcut::Search,
        group: Group::Window,
        label: || fl!("search"),
        shown: || "Ctrl+F".into(),
        chords: &[(Held::Ctrl, Press::Char("f"))],
    },
    Binding {
        shortcut: Shortcut::Undo,
        group: Group::Window,
        label: || fl!("key-undo"),
        shown: || "Ctrl+Z".into(),
        chords: &[(Held::Ctrl, Press::Char("z"))],
    },
    Binding {
        shortcut: Shortcut::Close,
        group: Group::Window,
        label: || fl!("key-close-window"),
        shown: || "Ctrl+W".into(),
        chords: &[(Held::Ctrl, Press::Char("w"))],
    },
    Binding {
        shortcut: Shortcut::Quit,
        group: Group::Window,
        label: || fl!("quit"),
        shown: || "Ctrl+Q".into(),
        chords: &[(Held::Ctrl, Press::Char("q"))],
    },
    Binding {
        shortcut: Shortcut::Shortcuts,
        group: Group::Window,
        label: || fl!("keyboard-shortcuts"),
        shown: || "Ctrl+?".into(),
        chords: &[
            (Held::Ctrl, Press::Char("?")),
            (Held::CtrlShift, Press::Char("?")),
            (Held::CtrlShift, Press::Char("/")),
        ],
    },
    Binding {
        shortcut: Shortcut::Escape,
        group: Group::Window,
        label: || fl!("key-escape"),
        shown: || fl!("shown-escape"),
        chords: &[],
    },
];

impl Held {
    fn matches(self, m: Modifiers) -> bool {
        let plain = !(m.control() || m.alt() || m.logo());
        match self {
            Held::Plain => plain,
            Held::Alt => m.alt(),
            Held::Ctrl => m.control() && !m.shift() && !m.alt() && !m.logo(),
            Held::CtrlShift => m.control() && m.shift() && !m.alt() && !m.logo(),
        }
    }
}

/// What pressing `key` with `modifiers` does.
pub fn shortcut(key: &Key, modifiers: Modifiers) -> Option<Shortcut> {
    KEYS.iter()
        .find(|b| {
            b.chords.iter().any(|&(held, press)| {
                held.matches(modifiers)
                    && match (press, key) {
                        (Press::Named(n), Key::Named(k)) => n == *k,
                        (Press::Char(c), Key::Character(k)) => c == k.as_str(),
                        _ => false,
                    }
            })
        })
        .map(|b| b.shortcut)
}
