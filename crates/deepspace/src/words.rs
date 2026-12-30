//! The words for what the scanner and the app's own kinds say.

use crate::lists::LinkNote;
use scanner::{format_size, why, Category, TimeLeft};

/// Every sentence of [`scanner::why`] with its translation.
type Sentence = (&'static str, fn() -> String);

const SAID: &[Sentence] = &[
    (why::ADMIN_NOT_ALLOWED, || fl!("why-admin-not-allowed")),
    (why::PATH_INCOMPLETE, || fl!("why-path-incomplete")),
    (why::PATH_DOTDOT, || fl!("why-path-dotdot")),
    (why::ROOT_FOLDER, || fl!("why-root-folder")),
    (why::HOME_UNKNOWN, || fl!("why-home-unknown")),
    (why::MOUNTED, || fl!("why-mounted")),
    (why::HOME_FOLDER, || fl!("why-home-folder")),
    (why::SYSTEM_FOLDER, || fl!("why-system-folder")),
    (why::OTHER_USER, || fl!("why-other-user")),
    (why::NOT_FOUND, || fl!("why-not-found")),
    (why::NOT_TRASHED, || fl!("why-not-trashed")),
    (why::CHANGED_INSIDE, || fl!("why-changed-inside")),
    (why::ALREADY_IN_TRASH, || fl!("why-already-in-trash")),
    (why::CONTAINS_TRASH, || fl!("why-contains-trash")),
    (why::NO_TRASH_HERE, || fl!("why-no-trash-here")),
    (why::CANNOT_CHANGE_FOLDER, || fl!("why-cannot-change")),
    (why::PATH_NO_NAME, || fl!("why-no-name")),
    (why::PATH_NO_FOLDER, || fl!("why-no-folder")),
    (why::CHANGED_SINCE_SCAN, || fl!("why-changed-since-scan")),
    (why::FILES_IS_LINK, || fl!("why-files-is-link")),
    (why::FILES_ELSEWHERE, || fl!("why-files-elsewhere")),
    (why::TRASH_UNREADABLE, || fl!("why-trash-unreadable")),
    (why::CHANGED_AFTER_ASKED, || fl!("why-changed-after-asked")),
    (why::TOO_DEEP, || fl!("why-too-deep")),
    (why::PART_NOT_A_FOLDER, || fl!("why-part-not-folder")),
    (why::STOPPED, || fl!("why-stopped")),
    (why::STOPPED_UNTOUCHED, || fl!("why-stopped-untouched")),
    (why::CHANGED_SINCE_CHOSEN, || {
        fl!("why-changed-since-chosen")
    }),
    (why::OTHER_DISK, || fl!("why-other-disk")),
    (why::MOUNTS_UNREAD, || fl!("why-mounts-unread")),
    (why::FOLDER_GONE, || fl!("why-folder-gone")),
    (why::NOT_IN_TRASH, || fl!("why-not-in-trash")),
    (why::TAKEN, || fl!("why-taken")),
    (why::NOT_PUT_BACK, || fl!("why-not-put-back")),
    (why::R_RUST, || fl!("reason-rust-crates")),
    (why::R_NPM, || fl!("reason-npm")),
    (why::R_GRADLE, || fl!("reason-gradle")),
    (why::R_PIP, || fl!("reason-pip")),
    (why::R_UV, || fl!("reason-uv")),
    (why::R_GO, || fl!("reason-go")),
    (why::R_APP_CACHE, || fl!("reason-app-cache")),
    (why::R_OLD_DOWNLOAD, || fl!("reason-old-download")),
    (why::R_IN_TRASH, || fl!("reason-in-trash")),
    (why::R_CARGO, || fl!("reason-rust-build")),
    (why::R_NODE, || fl!("reason-node")),
    (why::R_VENV, || fl!("reason-venv")),
    (why::R_CMAKE, || fl!("reason-cmake")),
    (why::R_TAGGED, || fl!("reason-tagged")),
    (why::R_REMOVED_APP, || fl!("reason-removed-app")),
    (why::R_EDITOR, || fl!("reason-editor-cache")),
    (why::R_BROWSER, || fl!("reason-browser-cache")),
    (why::R_PACKAGE_FILE, || fl!("reason-package-file")),
    (why::R_PACKAGE_MANAGER, || fl!("reason-package-manager")),
    (why::R_CRASH, || fl!("reason-crash-dump")),
    (why::R_TMP, || fl!("reason-old-temporary")),
    (why::C_FLATPAK, || fl!("command-flatpak")),
    (why::C_FLATPAK_ABOUT, || fl!("command-flatpak-about")),
    (why::C_DOCKER, || fl!("command-docker")),
    (why::C_DOCKER_ABOUT, || fl!("command-docker-about")),
    (why::C_PODMAN, || fl!("command-podman")),
    (why::C_PODMAN_ABOUT, || fl!("command-podman-about")),
    (why::C_JOURNAL, || fl!("command-journal")),
    (why::C_JOURNAL_ABOUT, || fl!("command-journal-about")),
    (why::C_KERNELS, || fl!("command-kernels")),
    (why::C_KERNELS_APT_ABOUT, || {
        fl!("command-kernels-apt-about")
    }),
    (why::C_KERNELS_DNF_ABOUT, || {
        fl!("command-kernels-dnf-about")
    }),
    (why::C_SNAP, || fl!("command-snap")),
    (why::C_SNAP_ABOUT, || fl!("command-snap-about")),
    (why::C_APT, || fl!("command-apt")),
    (why::C_APT_ABOUT, || fl!("command-apt-about")),
    (why::C_DNF, || fl!("command-dnf")),
    (why::C_DNF_ABOUT, || fl!("command-dnf-about")),
    (why::PATH_NOT_UTF8, || fl!("why-path-not-utf8")),
    (why::DISKS_UNLISTED, || fl!("disks-unlisted")),
];

fn sentence(text: &str) -> Option<String> {
    SAID.iter().find(|s| s.0 == text).map(|s| s.1())
}

/// `text` as the scanner says it, in the words of the translation files: a
/// sentence of [`scanner::why`], alone or after a name, with the count of
/// further failures or the note that the removal was stopped. Anything else,
/// such as the system's own error, stays as it is.
pub fn said(text: &str) -> String {
    if let Some(words) = sentence(text) {
        return words;
    }
    for stop in [why::STOPPED, why::STOPPED_UNTOUCHED] {
        let rest = text.strip_prefix(stop).and_then(|r| r.strip_prefix(". "));
        if let (Some(rest), Some(stopped)) = (rest, sentence(stop)) {
            return fl!("stopped-then", stopped = stopped, why = said(rest));
        }
    }
    let counted = text
        .strip_suffix(" more)")
        .and_then(|head| head.rsplit_once(" (and "))
        .filter(|(_, n)| n.parse::<u64>().is_ok());
    if let Some((first, more)) = counted {
        return fl!("and-more", first = said(first), more = more);
    }
    let made = text
        .strip_suffix(why::MADE_WHILE_RUNNING)
        .and_then(|head| head.strip_suffix(' '));
    if let Some(path) = made {
        return fl!("made-while-running", path = path);
    }
    for (english, words) in SAID {
        let name = text
            .strip_suffix(english)
            .and_then(|head| head.strip_suffix(": "));
        if let Some(name) = name {
            return fl!("named-why", name = name, why = words());
        }
    }
    text.into()
}

pub fn category(c: Category) -> String {
    match c {
        Category::Video => fl!("category-video"),
        Category::Audio => fl!("category-audio"),
        Category::Images => fl!("category-images"),
        Category::Documents => fl!("category-documents"),
        Category::Archives => fl!("category-archives"),
        Category::DiskImages => fl!("category-disk-images"),
        Category::Packages => fl!("category-packages"),
        Category::Code => fl!("category-code"),
        Category::Models => fl!("category-models"),
        Category::Print3d => fl!("category-print-3d"),
        Category::BuildOutput => fl!("category-build-output"),
        Category::VersionControl => fl!("category-version-control"),
        Category::Other => fl!("category-other"),
    }
}

pub fn time_left(left: TimeLeft) -> String {
    match left {
        TimeLeft::Seconds(n) => fl!("left-seconds", n = n),
        TimeLeft::Minutes(n) => fl!("left-minutes", n = n),
        TimeLeft::Hours(n) => fl!("left-hours", n = n),
    }
}

/// The age band `i` of [`crate::lists::AGE_EDGES`].
pub fn age(i: usize) -> String {
    match i {
        0 => fl!("age-1-2"),
        1 => fl!("age-2-3"),
        2 => fl!("age-3-5"),
        _ => fl!("age-5"),
    }
}

/// A smallest size a list can be narrowed to, one of
/// [`crate::lists::MIN_SIZES`].
pub fn min_size(bytes: u64) -> String {
    match bytes {
        0 => fl!("any-size"),
        1_000_000 => "1 MB".into(),
        10_000_000 => "10 MB".into(),
        100_000_000 => "100 MB".into(),
        _ => "1 GB".into(),
    }
}

pub fn link_note(note: LinkNote) -> String {
    match note {
        LinkNote::CountedElsewhere => fl!("link-counted-elsewhere"),
        LinkNote::Shared => fl!("link-shared"),
    }
}

/// A disk's name. The one mounted at `/` is named by the app, the others by
/// their label.
pub fn disk_name(d: &scanner::Disk) -> String {
    match d.mount == std::path::Path::new("/") {
        true => fl!("disk-system"),
        false => d.name.clone(),
    }
}

/// "1 item", "4,279,355 items".
pub fn items(n: u64) -> String {
    fl!("items", count = n, shown = crate::view::thousands(n))
}

pub fn files(n: u64) -> String {
    fl!("files", count = n, shown = crate::view::thousands(n))
}

/// The bytes as a size, "under" the smallest one kept for an earlier scan.
pub fn kept_size(size: u64) -> String {
    if size == 0 {
        let size = format_size(scanner::history::MIN_FOLDER_BYTES);
        fl!("under-size", size = size)
    } else {
        format_size(size)
    }
}
