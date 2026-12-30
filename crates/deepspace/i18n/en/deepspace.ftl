## Plurals. { $shown } is the count with a comma between the thousands.

items = { $count ->
    [one] 1 item
   *[other] { $shown } items
}
files = { $count ->
    [one] 1 file
   *[other] { $shown } files
}

## Header and search

choose-another-folder = Choose another folder
search-files = Search files
search-tip = Search (Ctrl+F)
stop-scan-tip = Stop the scan
scan-again = Scan again

## Start page

start-title = What's using your disk?
folders = Folders
home = Home
recent = Recent
choose-a-folder = Choose a folder…
disk-system = System
disk-free = { $size } free
disk-used = { $used } of { $total } used · { $mount }
disk-free-of = { $free } free of { $total }

## The list of pages

page-overview = Overview
page-cleanup = Cleanup
page-largest = Largest files
page-old = Old files
page-duplicates = Duplicates
page-grew = What grew
page-search = Search results

## Overview

up-scan = Scan the folder above
up-folder = Up one folder (Backspace)
cant-open-folder = You can't open this folder
folder-empty = This folder is empty
rings = Rings
blocks = Blocks
stopped-incomplete = Stopped, sizes are incomplete
used-by-system = { $size } more is used by the system itself, by snapshots or by files that are still open.
unseen-in-use = { $size } in use that this scan can't see.
folders-unread = { $count ->
    [one] 1 folder couldn't be read.
   *[other] { $shown } folders couldn't be read.
}
scanning = Scanning…
scanning-items = { $count ->
    [one] Scanning… 1 item
   *[other] Scanning… { $shown } items
}
scan-as-admin = Scan as administrator
rest-more = { $count ->
    [one] 1 item more
   *[other] { $shown } smaller items
}
smaller-items = { $count ->
   *[other] { $shown } smaller items
}
scanned-at = Scanned at { $time }
content-sizes = Content sizes
other-disk = Other disk
kind-file = File
kind-link = Link
facts-changed = { $what } · changed { $date }
partly-unreadable = Some of this folder can't be read, so it may be larger
app-data = Holds settings and data of your apps
preview-tip = Preview (Space)
open = Open
open-terminal = Open a terminal here
show-in-files = Show in Files
copy-path = Copy the path
deselect = Deselect
select-for-deleting = Select for deleting
select-for-deleting-tip = Select for deleting (Delete)
free-space = Free space
hidden-space = Hidden space

## Time left of a scan

left-seconds = About { $n } s left
left-minutes = About { $n } min left
left-hours = About { $n } h left
compared-with-last = Compared with the last scan

## List pages

after-scan = Available when the scan is done
looking = Looking…
old-about = Over 10 MB, unchanged for a year
names-with = Names with “{ $query }”
select-an-item = Select an item to see more
all-types = All types
any-size = Any size
size-and-up = { $size } and up
any-time = Any time
over-one-year = Over 1 year ago
over-three-years = Over 3 years ago
clear = Clear
show-all = Show all
no-results = No results
nothing-found = Nothing found
reason-folder = { $reason } · { $folder }

## File types

category-video = Video
category-audio = Audio
category-images = Images
category-documents = Documents
category-archives = Archives
category-disk-images = Disk images
category-packages = Packages
category-code = Code
category-models = AI models
category-print-3d = 3D and print
category-build-output = Build output
category-version-control = Version control
category-other = Other

## Charts

age-1-2 = 1–2 years
age-2-3 = 2–3 years
age-3-5 = 3–5 years
age-5 = 5+ years
chart-cleanup-hint = Press a bar to show only that kind
chart-types-hint = Everything in this scan, by type. Press one to filter the list.
chart-ages-hint = Files over 10 MB by time since they changed. Press a column to filter.
chart-untouched = Untouched { $age } · { $size } · { $files }

## Cleanup

nothing-to-clean = Nothing to clean up
items-selected = { $items } · { $selected } selected
commands = Commands
commands-to-run = { $count ->
    [one] 1 item to run yourself
   *[other] { $shown } items to run yourself
}
showing-one-kind = Showing one kind
empty-trash-button = Empty Trash…
select-all = Select all
select-none = Select none
items-more = { $count ->
    [one] 1 item more
   *[other] { $shown } items more
}
commands-about = Deepspace does not run these. Copy one, paste it into Terminal and press Enter.
up-to = Up to { $size }
copy = Copy
kind-trash = Trash
kind-trash-about = Deleted items you can still put back.
kind-packages = Downloaded packages
kind-packages-about = Downloaded packages that are fetched again when needed.
kind-app-cache = Temporary files of apps
kind-app-cache-about = Data apps keep to start faster. They rebuild it.
kind-old-downloads = Old downloads
kind-old-downloads-about = Downloads not changed for 90 days. Check before deleting.
kind-build = Build folders
kind-build-about = Files that programming tools made. They make them again when needed.
kind-editor-cache = Temporary files of editors and browsers
kind-editor-cache-about = Temporary files of editors, browsers and chat apps. Settings and profiles stay.
kind-flatpak = Data of removed apps
kind-flatpak-about = Data of Flatpak apps that are no longer installed.
kind-system-cache = Temporary system files
kind-system-cache-about = Package downloads, crash dumps and old temporary files. Needs administrator rights.

## Why a cleanup item is offered

reason-rust-crates = Downloaded Rust crates
reason-npm = npm download cache
reason-gradle = Gradle cache
reason-pip = pip download cache
reason-uv = uv download cache
reason-go = Downloaded Go modules
reason-app-cache = App cache, rebuilt when needed
reason-old-download = Not modified for 90 days
reason-in-trash = Already in the trash
reason-rust-build = Rust build output
reason-node = Node packages, restored by npm
reason-venv = Python virtual environment
reason-cmake = CMake build folder
reason-tagged = Marked as temporary by the program that made it
reason-removed-app = Data of an app that is no longer installed
reason-editor-cache = Editor cache, rebuilt when needed
reason-browser-cache = Browser cache, rebuilt when needed
reason-package-file = Downloaded package file
reason-package-manager = Package manager cache
reason-crash-dump = Crash dump
reason-old-temporary = Temporary file not changed for 30 days

## Commands the app only shows

command-flatpak = Leftover parts of Flatpak apps
command-flatpak-about = Shared parts that no installed app needs.
command-docker = Docker images and containers
command-docker-about = Stopped containers, unused networks, dangling images and build cache.
command-podman = Podman images and containers
command-podman-about = Stopped containers, unused pods and dangling images.
command-journal = Old system logs
command-journal-about = Deletes logs older than four weeks.
command-kernels = Old versions of the system core (kernels)
command-kernels-apt-about = Versions that are no longer needed.
command-kernels-dnf-about = Versions older than the two newest.
command-snap = Old versions of Snap apps
command-snap-about = Snap keeps them after an update. Run the list first to check.
command-apt = Downloaded apt packages
command-apt-about = Package files apt keeps after installing.
command-dnf = Downloaded dnf packages
command-dnf-about = Package files dnf keeps after installing.

## Duplicates

duplicates-title = Duplicate files
duplicates-about = In each group the oldest copy is kept and the others are selected, except in code projects
listing-files = Listing files…
checking-copies = Checking the copies…
stop = Stop
read-of-total = { $read } of { $total }
files-of-at-least = Files of at least
search-again = Search again
find-duplicates = Find duplicates
search-stopped = Stopped
no-duplicates = No duplicates
duplicates-summary = { $items_count ->
    [one] 1 item
   *[other] { $items_shown } items
} in { $groups_count ->
    [one] 1 group
   *[other] { $groups_shown } groups
} · { $size } could be freed
duplicates-skipped = { $summary } · { $skipped } skipped (changed or unreadable)
group-heading = { $size } × { $copies } · { $wasted } wasted
same-date = Same date: choose the copy to keep
groups-not-listed = { $count ->
    [one] 1 group more, smaller groups are not listed. None of their copies are selected.
   *[other] { $shown } groups more, smaller groups are not listed. None of their copies are selected.
}
oldest = { $date } · oldest
in-code-project = in a code project
last-copy-stays = The last copy stays. Deselect another copy first.
link-counted-elsewhere = Same file as another one, counted there
link-shared = Same file is in another place too

## What grew

stopped-cant-compare = This scan was stopped, so it can't be compared
comparing = Comparing…
changed-since = Changed since { $date }, sizes on disk
nothing-to-compare = Nothing to compare yet
scan-later = Scan this folder again later
nothing-grew = No folder grew or shrank by 10 MB or more
under-size = under { $size }
scan-not-kept = This scan was not kept for next time: { $error }

## Menus

menu-file = File
menu-edit = Edit
menu-view = View
menu-open-folder = Open folder…
menu-disks-and-folders = Disks and folders
quit = Quit
undo = Undo
menu-search = Search…
preview = Preview
size-on-disk = Size on disk
content-size = Content size
show-sidebar = Show sidebar
menu-shortcuts = Keyboard shortcuts…
menu-about = About { $name }…

## Drawers

about-comments = Disk usage viewer for the COSMIC™ desktop
source-code = Source code
send-feedback = Send feedback
close = Close
keyboard-shortcuts = Keyboard shortcuts
keys-move = Move around
keys-item = Selected item
keys-window = Window
key-previous = Previous item
key-next = Next item
key-open = Open the folder
key-up = Up one folder
key-mark = Select for deleting, or deselect
key-open-folder = Open a folder
search = Search
key-undo = Undo the move to the Trash
key-close-window = Close window
key-escape = Close, clear the search or deselect
shown-open = Enter, →
shown-up = Backspace, ←, Alt+↑
shown-space = Space
shown-delete = Delete
shown-escape = Esc

## Review bar and dialog

selected-total = { $count ->
    [one] 1 item selected · { $size }
   *[other] { $shown } items selected · { $size }
}
review = Review…
cant-be-deleted = Can't be deleted: { $why }
empties-trash = Deleting empties it, the folder stays · { $path }
already-in-trash = Already in a Trash · { $path }
delete-permanently-more = Delete permanently…
only-permanently = Already in a Trash, so it can only be deleted permanently.
trash-keeps-space = Items in the Trash can be put back, and still take space, until it is emptied.
only-permanent-deletes = Already in a Trash, so only Delete permanently deletes: { $names }.
two-sentences = { $first } { $second }
delete-question = { $count ->
    [one] Delete 1 item ({ $size })?
   *[other] Delete { $shown } items ({ $size })?
}
cancel = Cancel
move-to-trash = Move to Trash
empty-trash-question = Empty Trash?
will-be-deleted-items = { $count ->
    [one] 1 item, { $size }, will be deleted and can't be put back.
   *[other] { $shown } items, { $size }, will be deleted and can't be put back.
}
empty-trash = Empty Trash
delete-permanently-question = { $count ->
    [one] Delete 1 item permanently?
   *[other] Delete { $shown } items permanently?
}
will-be-deleted = { $size } will be deleted and can't be put back.
delete-permanently = Delete permanently
back = Back
looking-at-trash = Looking at the Trash…
moving-to-trash = Moving to Trash…
deleting = Deleting…
stopping = Stopping…
files-of = { $done } of { $all } files
done-of = { $done } of { $all } done
sentence = { $text }.
delete-as-admin-more = Delete as administrator…
trash-not-emptied = The Trash was not emptied
done-with-problems = Done, with problems
could-not-be-moved = { $count ->
    [one] 1 item could not be moved
   *[other] { $shown } items could not be moved
}
could-not-be-deleted = { $count ->
    [one] 1 item could not be deleted
   *[other] { $shown } items could not be deleted
}
delete-items-as-admin = { $count ->
    [one] Delete 1 item as administrator…
   *[other] Delete { $shown } items as administrator…
}
close-button = Close
delete-as-admin-question = { $count ->
    [one] Delete 1 item as administrator?
   *[other] Delete { $shown } items as administrator?
}
admin-explanation = Your account isn't allowed to remove these. With the administrator password they are deleted permanently: { $size }, not moved to the Trash.
deleting-as-admin = Deleting as administrator…
waiting-for-password = Waiting for the administrator password, then deleting.

## What a removal did

trash-emptied = Trash emptied
deleted-from-trash = { $count ->
    [one] 1 item deleted from the Trash
   *[other] { $shown } items deleted from the Trash
}
moved-to-trash = { $count ->
    [one] 1 item moved to the Trash
   *[other] { $shown } items moved to the Trash
}
items-deleted = { $count ->
    [one] 1 item deleted
   *[other] { $shown } items deleted
}
deleted-as-admin = { $count ->
    [one] 1 item deleted as administrator
   *[other] { $shown } items deleted as administrator
}
files-deleted = { $count ->
    [one] 1 file deleted
   *[other] { $shown } files deleted
}
more-files-deleted = { $count ->
    [one] 1 more file deleted
   *[other] { $shown } more files deleted
}
size-freed = { $size } freed
joined-parts = { $first }, { $second }
part-deleted = Part of it is deleted
nothing-deleted = Nothing was deleted
new-items-kept = { $count ->
    [one] 1 new item was kept
   *[other] { $shown } new items were kept
}
rest-kept = The rest was kept
stopped-before-emptied = Stopped before it was emptied
empty-to-free = Empty the Trash to free the space
put-back = { $count ->
    [one] 1 item put back
   *[other] { $shown } items put back
}

## Lines about something that did not work

folder-gone = This folder no longer exists: { $path }
no-permission-to-scan = You don't have permission to scan { $path }.
cant-scan = Can't scan { $path }.
disks-unlisted = The disks could not be listed.
one-copy-stays-one = One copy of each duplicate stays, so { $name } is no longer selected.
one-copy-stays-more = One copy of each duplicate stays, so { $name } and { $more } more are no longer selected.
one-copy-stays = One copy of each duplicate stays. Deselect another copy first.
trash-error = Trash: { $why }
trash-refused = Trash: { $why }.
admin-scan-late = The administrator scan ended before you deleted. Scan again to see the result.
terminal-failed = The terminal didn't start: { $error }
no-terminal = No terminal app was found
link-failed = The link didn't open: { $error }
choose-folder-title = Choose a folder to scan
no-previewer = Previews need the Previewer app (cosmic-ext-previewer), which isn't installed
changed-one = { $name } changed and is no longer selected.
no-other-copy = No other copy of { $name } is left, so it is no longer selected.
changed-many = { $count ->
    [one] 1 item changed and are no longer selected.
   *[other] { $shown } items changed and are no longer selected.
}
no-other-copy-unchanged = No other copy of { $name } is left that is unchanged, so this one was left alone.
not-installed = Deepspace is not fully installed. Install it again.
password-window-failed = The password window could not be opened.
admin-not-read = The folder could not be read as administrator.
admin-not-deleted = Not deleted.
admin-not-authorized = Not authorized, so nothing was done.
admin-no-password = The administrator password was not accepted or could not be asked for.

## Why something could not be done. $name is a file or folder.

named-why = { $name }: { $why }
and-more = { $first } (and { $more } more)
stopped-then = { $stopped }. { $why }
made-while-running = { $path } is made by the system while it runs and takes no space
why-admin-not-allowed = Not removed as administrator: it belongs to the system or another user
why-path-incomplete = The path is not complete
why-path-dotdot = The path contains ".."
why-root-folder = The root folder cannot be removed
why-home-unknown = The home folder is not known
why-mounted = A mounted disk is here or inside
why-home-folder = The home folder, or a folder that holds it
why-system-folder = A system folder
why-other-user = Another user's folder
why-not-found = it can't be found
why-not-trashed = it could not be moved to the Trash
why-changed-inside = something in it changed since the scan; scan again
why-already-in-trash = it is already in a Trash; delete it permanently
why-contains-trash = this folder contains the Trash
why-no-trash-here = there is no Trash on this disk. Delete it permanently instead
why-cannot-change = you can't change this folder
why-no-name = The path has no name
why-no-folder = The path has no folder
why-changed-since-scan = it changed since the scan; scan again
why-files-is-link = its files folder is a link, so nothing was deleted
why-files-elsewhere = its files folder is on another disk, so nothing was deleted
why-trash-unreadable = it can't be read, so nothing was deleted
why-changed-after-asked = it changed after you were asked, so it was kept
why-too-deep = folders are nested too deeply
why-part-not-folder = it is not a folder on this disk, so it was left alone
why-stopped = Stopped
why-stopped-untouched = Stopped before anything in it was deleted
why-changed-since-chosen = it changed since it was chosen
why-other-disk = it is on another disk
why-mounts-unread = Could not read the list of mounted disks
why-folder-gone = its folder is gone; it is still in the Trash
why-not-in-trash = it was not found in the Trash
why-taken = something else is there now; it is still in the Trash
why-not-put-back = it could not be put back; it is still in the Trash
why-path-not-utf8 = path is not valid UTF-8
