#![cfg_attr(not(test), warn(clippy::print_stderr, clippy::print_stdout))]

// First, so every module below sees `fl!`.
#[macro_use]
mod fl;

pub mod actions;
pub mod admin;
pub mod app;
pub mod arctext;
pub mod browse;
pub mod chart;
pub mod color;
pub mod dupes;
pub mod keys;
pub mod leave;
pub mod lists;
// The same file in every app that has it, in the 2024 style.
#[rustfmt::skip]
mod shape;
pub mod pagechart;
pub mod prefs;
pub mod preview;
pub mod recents;
pub mod review;
pub mod scanbar;
pub mod sunburst;
pub mod thumbs;
pub mod treemap;
pub mod treemap_view;
pub mod view;
pub mod words;

pub const APP_NAME: &str = "Deepspace";
pub const APP_ID: &str = "dev.kuiperbelt.Deepspace";
/// The ID of earlier versions.
pub const OLD_APP_ID: &str = "io.github.prestonbrown.cosmic-ext-deepspace";

/// A user's "open folders with Deepspace" choice names the app by its ID.
/// Called first at each start.
pub fn keep_default_app() {
    let Some(config) = cosmic_ext_new_id::xdg("XDG_CONFIG_HOME", ".config") else {
        return;
    };
    if let Err(e) = cosmic_ext_new_id::rename_default_app(&config, OLD_APP_ID, APP_ID) {
        cosmic_ext_log::warning!(
            "default-app-not-carried",
            "The default app of the earlier version was not taken over: {}",
            e.kind()
        );
    }
}
