#![cfg_attr(not(test), warn(clippy::print_stderr, clippy::print_stdout))]

use clap::Parser;
use cosmic::iced::{Limits, Size};
use deepspace::app::{App, Flags};

#[derive(Parser)]
#[command(
    name = "cosmic-ext-deepspace",
    version,
    about = "Shows what fills a disk"
)]
struct Args {
    /// Folder to scan right away
    path: Option<std::path::PathBuf>,
}

fn main() -> cosmic::iced::Result {
    let args = Args::try_parse();
    // --help and --version print their answer alone: the start is noted only for a window.
    let start = match args {
        Ok(_) => cosmic_ext_log::start,
        Err(_) => cosmic_ext_log::start_quietly,
    };
    start("cosmic-ext-deepspace", env!("CARGO_PKG_VERSION"));
    deepspace::keep_default_app();
    let args = args.unwrap_or_else(|e| e.exit());
    let settings = cosmic::app::Settings::default()
        .size(Size::new(1180.0, 780.0))
        .size_limits(Limits::NONE.min_width(420.0).min_height(380.0));
    cosmic::app::run::<App>(settings, Flags { path: args.path })
}
