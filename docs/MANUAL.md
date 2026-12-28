# Deepspace manual

Deepspace shows what fills a folder or a disk on the COSMIC desktop, and removes what you pick after you have
reviewed it. For installing and for what it stores, see the [README](../README.md).

## Contents

- [Scanning a folder or disk](#scanning-a-folder-or-disk)
- [Reading the overview](#reading-the-overview)
- [Looking at one item](#looking-at-one-item)
- [Cleanup](#cleanup)
- [Largest files, old files and search](#largest-files-old-files-and-search)
- [Duplicates](#duplicates)
- [What grew](#what-grew)
- [Removing items](#removing-items)
- [Administrator rights](#administrator-rights)
- [Settings](#settings)
- [Keyboard reference](#keyboard-reference)
- [Command line](#command-line)
- [Troubleshooting](#troubleshooting)

## Scanning a folder or disk

The start page lists your disks with their free space, your home folder and up to six folders you scanned
recently. Click one, or use **Choose a folder…**. You can also pass a folder on the command line, or open a
folder with Deepspace from your file manager.

The chart fills while the scan runs. A bar shows progress and, after a few seconds, the time left. The first
scan of a folder has nothing to measure against, so its bar moves without filling. The stop button at the top
right stops a scan; afterward it scans the folder again. The house button beside the menus, or **File**, **Disks
and folders**, goes back to the start page. A narrow window has only the menu entry.

A scan reads names, sizes and dates. It does not follow symbolic links or enter other mounted disks, and a file
with several hard links is counted once, under the first of its names; the lists say which names have others.

## Reading the overview

![A folder as a ring chart beside its largest items](images/overview.png)

The ring chart shows the folder named in the middle. The inner ring is what is directly inside it, each ring
further out is one level deeper, and the angle of a segment is its share of the folder. Items too small to draw
are merged into a grayish segment.

The sidebar switches between the Overview, Cleanup and the other pages. The button at the top left, or **View**,
**Show sidebar**, shows or hides it. In a window narrower than 980 pixels it starts hidden, and in a window
narrower than 650 it lies over the page until you pick something. A small window also puts the list under the
chart and the details under a list, and leaves out the charts above lists. A window that is both narrow and very
short also leaves out the Overview chart.

The **File**, **Edit** and **View** menus hold what the buttons do, and the keys.

- Click a folder, in the chart or in the list, to open it.
- Click the middle of the ring chart, or the up button above the chart, to go back up. At the top of a scan, the up button
  scans the folder above.
- Click a file to select it.

The list beside the chart shows the same folder, largest first, up to 200 items. Below it is the number of
items scanned and a button that switches between **Size on disk** (the space used) and **Content size** (the
length of the files).

The two buttons above the chart switch between the rings and a treemap, where each rectangle's area is its
size.

![The same folder as a treemap](images/treemap.png)

When the scan covers a whole disk, the top level of the chart also shows its free space and any large enough
space in use that the scan did not see. This needs **Size on disk**.

## Looking at one item

The panel above the list describes the selected item, or the folder in view: size, path, item count and the date
it changed. A selected file also shows a thumbnail when the system can make one. The buttons under it:

- **Preview** (files): opens [Previewer](https://github.com/kuiperbelt-dev/cosmic-ext-previewer), if it is
  installed.
- **Open** (files): opens it in its default app.
- **Open a terminal here** (folders and links).
- **Show in Files**: shows it in your file manager.
- **Copy the path**.
- **Select for deleting**, or **Deselect**. The scanned folder itself has no such button.

Right-clicking a row opens a menu with **Select for deleting**.

## Cleanup

The Cleanup page lists things in the scanned folder that can usually be removed to free space. Nothing is
selected for you. Pick a group on the left (from a menu in a narrow window), select items, then [review](#removing-items) them. **Select all** and
**Select none** apply to the whole group. The chart shows the size of each group; click one to show only that
group.

![Cleanup suggestions grouped by kind](images/cleanup.png)

Only what is inside the scanned folder is listed, so scan your home folder to see most of it. Read what each
group covers before selecting all of it.

The **Trash** group lists what the Trash holds and has **Empty Trash…**. It looks at the Trash again, asks once
with that count and size, and deletes only what it counted: what you throw away meanwhile stays. A Trash whose
`files` folder is a link or on another disk is left as it is.

| Group | What it lists |
|---|---|
| Trash | Your Trash folder, and your trash folder at the top of the scanned disk |
| Downloaded packages | `~/.cargo/registry`, `~/.npm/_cacache`, `~/.gradle/caches`, `~/.cache/pip`, `~/.cache/uv`, `~/go/pkg/mod` |
| Temporary files of apps | Each file or folder directly in `~/.cache` and in `~/.var/app/<app>/cache` |
| Temporary files of editors and browsers | Cache folders of VS Code, Code - OSS, Code Insiders, VSCodium, Cursor, Chrome, Chromium, Brave, Edge, Slack, Discord and Signal |
| Data of removed apps | The whole `~/.var/app/<app>` folder of an app that is no longer installed, including its settings and saved data |
| Old downloads | Files and folders directly in your Downloads folder with nothing changed in them for 90 days |
| Build folders | `target` next to `Cargo.toml`, `node_modules` next to `package.json`, Python `.venv` or `venv`, CMake `build`, and folders marked with `CACHEDIR.TAG` |
| Temporary system files | Downloaded `.deb` files in `/var/cache/apt/archives`, `/var/cache/dnf`, crash dumps in `/var/lib/systemd/coredump`, and items in `/var/tmp` unchanged for 30 days |

Things to check before you remove them:

- A folder in Downloads is as new as the newest thing anywhere inside it. One with an unreadable part is not listed.
- The date is when a file was last changed. Files unpacked from an archive often keep the date they had in it, so
  a recent download can count as old.
- A virtual environment or `node_modules` has to be installed again before the project runs.
- Deleting a Trash empties it for good. The Trash folder itself stays.

`CARGO_HOME`, `XDG_CACHE_HOME` and `XDG_DATA_HOME` are followed. The Downloads folder is the one in
`~/.config/user-dirs.dirs`, else `~/Downloads`. If that is a system folder, or holds your home folder, settings,
data or caches, no old downloads are listed. A cache with your Downloads folder inside is not listed either.

**Commands.** Some things should be removed by the tool that owns them. The last entry on the left shows
commands for those, with a **Copy** button. Deepspace never runs them. You see the ones that apply to your
system:

| Command | What it removes |
|---|---|
| `flatpak uninstall --unused` | Runtimes and extensions no app needs |
| `docker system prune` | Stopped containers, unused networks, dangling images and build cache |
| `podman system prune` | Stopped containers, unused pods and dangling images |
| `sudo journalctl --vacuum-time=4weeks` | Logs older than four weeks |
| `sudo apt autoremove --purge` | Old kernels and other packages apt no longer needs |
| `sudo snap remove <name> --revision=<n>` | Old versions of Snap apps |
| `sudo apt clean` | Package files apt keeps after installing |

## Largest files, old files and search

![The largest files, with a chart of their types](images/largest.png)

**Largest files** lists the 300 biggest files in the scan. **Old files** lists files of at least 10 MB that
have not changed for a year, also up to 300. Each page has a chart, of file types or of ages; click a bar to narrow the list,
and click it again to widen it.

When the scan is done, type in **Search files** to search files and folders; <kbd>Ctrl</kbd>+<kbd>F</kbd> goes there.
A narrow window has a magnifier that opens the box. Plain text matches any part of a
name; with `*` or `?` the whole name has to match. Case is ignored. Up to 300 results are listed, largest first.

Under each chart, and on the search page, you can filter by type, smallest size and how long ago a file
changed. The Old files page has no "changed" filter; use its chart. A filtered search lists only files.
**Clear** removes the filters. They are kept between runs, one set for each page.

Click a row to select it and see it in the panel on the right, or under the list in a small window. Tick its box
to select it for deleting.

## Duplicates

The Duplicates page finds files with identical content inside the scanned folder. Choose the smallest file size
(100 KB, 1 MB, 10 MB or 100 MB; 1 MB to start with) and press **Find duplicates**.

![Groups of identical files, with newer copies selected](images/duplicates.png)

Files count as duplicates when their bytes are the same. Names and dates don't matter. Files of equal size are
compared by a hash of their start and end, then by a hash of the whole file, then byte by byte. Symbolic links
are ignored, and two hard links to one file are not duplicates.

The search selects copies for you:

- In each group the copy with the oldest change date is kept and the others are selected.
- If the two oldest copies have the same change time, none is selected. Choose the ones to delete.
- A copy inside a source code project (a folder with `.git`, `Cargo.toml`, `package.json` or the like) is not selected.
- A copy that changed since the scan is not selected.
- The 200 groups that waste the most space are listed. Nothing in the rest is selected.

Change the selection as you like. One copy of each group has to stay: the box of the last unselected copy is grayed
out, and a folder that would take every copy with it cannot be selected. Just before deleting Deepspace checks that
an unmarked copy is still there and unchanged. If none is, it leaves the item alone.

Selected copies count like any other item. Nothing happens to them until you [review](#removing-items) them.

## What grew

After a complete scan Deepspace keeps the size of each folder of 10 MB or more. The next time you scan the
same folder, this page lists up to 200 folders that grew or shrank by 10 MB or more since then, by size on disk. Where one folder
inside accounts for at least 90% of a change, the outer folder is left out. Click a row to open that folder, if it
is still there.

![Folders that changed since the earlier scan](images/grew.png)

The last ten scans of each folder are kept. Stopped scans and administrator scans are not compared.

## Removing items

Select items with a tick box, the trash button in the panel, **Select for deleting** in the menu a right-click opens, or <kbd>Delete</kbd>.
Selecting a folder selects everything in it, including what is added to it before you delete it. A bar at the bottom
shows how much is selected. **Clear** deselects everything. **Review…** opens the list once the scan is done. The selection
stays through a new scan for every item that is
still the same, and ends when you leave the scan. An item that changed is dropped from it, and Deepspace says so.

![The review dialog listing the selected items](images/review.png)

In the review, untick anything to keep it, then choose:

- **Move to Trash** starts at once. You can put the items back until the Trash is emptied, and the space comes
  back only then.
- **Delete permanently…** asks a second time. Deleted items cannot be put back.

<kbd>Enter</kbd> moves to the Trash. It never deletes. <kbd>Esc</kbd> goes back one step.

Items already in a Trash can only be deleted permanently. When everything selected is in one, that is the only
choice; otherwise the dialog names them, and **Move to Trash** leaves them selected.

**Stop** ends a permanent deletion at once, also inside a folder; a move to the Trash finishes the item under
way. No other item is started. Closing the window does the same. When only part of a folder was deleted, the
dialog says how many files are gone, and the sizes count what is left.

When everything went well the dialog closes and a short message says what was done. After a move to the Trash it
has **Undo** (also <kbd>Ctrl</kbd>+<kbd>Z</kbd> and in the **Edit** menu), which puts the items back where they were. Nothing at the old place is replaced: an item whose name
is taken, or whose folder is gone, stays in the Trash. The message goes away after a few seconds; after that, use
the Trash in your file manager.

When something could not be removed, the dialog stays and lists it with the reason.

Each item is checked again just before it is removed. If it is no longer the same file or folder that you
marked, it is left alone. So is a file whose size or date changed since the scan, and an item in Downloads or
`/var/tmp` if something in it changed. Other folders go with whatever is in them by then. Removal deletes a symbolic link itself, never what it points to, and does not go into
another disk.

**Never removed.** The review shows these as "Can't be deleted":

- your home folder and the folders above it
- a mount point, or a folder with a disk mounted inside it
- `/`, the folders directly under it that belong to the system, and everything in `/usr`, `/etc`, `/boot`,
  `/bin`, `/sbin`, `/lib`, `/dev`, `/proc`, `/sys` and `/run` (removable media in `/run/media` and your own
  folders under `/usr/local` are allowed)
- shared folders such as `/var/lib`, `/var/log`, `/var/cache` and `/var/tmp` themselves (items inside them can
  be removed)
- another user's home folder itself

**Items that cannot go to the Trash.** Items on some volumes, such as a btrfs subvolume, fail with a message
saying to delete them permanently. Items on another disk go to that disk's own trash folder.

## Administrator rights

Deepspace runs as you. It asks for the administrator password, through `pkexec`, in two cases.

**Scanning.** At the top of a scan, when folders could not be read or the disk holds more than the scan saw, a
**Scan as administrator** button appears. It scans the same folder again with full rights and only reads. What
you then remove is still removed as you.

**Deleting.** When items fail only because your account lacks permission, the last page of the review offers
**Delete … as administrator…**. After you confirm and give the password, they are deleted permanently. They do
not go to the Trash.

With administrator rights Deepspace deletes only:

- inside your home folder
- inside `/tmp`, `/var/tmp`, `/var/log`, `/var/cache`, `/var/lib/docker`, `/var/lib/containers`,
  `/var/lib/systemd/coredump`, `/srv`, `/mnt`, `/media` and `/run/media`
- in folders at the top level that are not part of the system, such as `/data`

It never deletes another user's files under `/home`, hidden items or `systemd-private-*` folders directly in
`/tmp` or `/var/tmp`, or anything in the "Never removed" list above.

## Settings

There is no settings window. Deepspace remembers these choices:

| Choice | Default |
|---|---|
| Rings or treemap | Rings |
| Type, size and age filters, for Largest files, Old files and search | None |

The size switch (**Size on disk** to start with) and the smallest duplicate size (1 MB) are not kept. The
window follows the COSMIC theme. Chart colors are fixed.

## Keyboard reference

Press <kbd>Ctrl</kbd>+<kbd>?</kbd> to see this list in the app.

| Key | Does |
|---|---|
| Up | Previous item in the list |
| Down | Next item in the list |
| Enter or Right | Open the selected folder; in a dialog, Enter presses its main button |
| Backspace, Left or Alt+Up | Up one folder |
| Space | Preview the selected file |
| Delete | Select the item for deleting, or deselect it |
| Ctrl+F | Search |
| Ctrl+O | Open a folder |
| Ctrl+Z | Undo the latest move to the Trash |
| Ctrl+W, Ctrl+Q | Close the window, quit |
| Ctrl+? | Show or hide the keyboard shortcuts |
| Esc | Close the dialog, menu or panel, clear the search, or deselect |

Up, Down and going up a folder work on the Overview page. The Back button of a mouse, pressed over the chart, also
goes up.

## Command line

```sh
cosmic-ext-deepspace [FOLDER]
cosmic-ext-deepspace --help
cosmic-ext-deepspace --version
```

With a folder, the scan starts as soon as the window opens.

The scanner the app uses for administrator scans also prints a size tree in a terminal. It is not on your
`PATH`:

```sh
/usr/libexec/cosmic-ext-deepspace/dspace-scan --depth 1 ~/Projects
```

| Option | Does |
|---|---|
| `--depth N` | Print at most N levels (32) |
| `--apparent` | Show file lengths instead of space used |
| `--cross-mounts` | Continue into other mounted disks |
| `--json` | Write one JSON event per line |
| `-q`, `--quiet` | No progress output |

## Troubleshooting

**"… couldn't be read."** Your account can't open some folders, so totals are low. Use **Scan as
administrator**.

**"… in use that this scan can't see."** The disk holds more than the scan found: unreadable folders,
filesystem data, snapshots, or deleted files a program still has open.

**"… is made by the system while it runs and takes no space."** Folders such as `/proc` and `/sys` are not scanned.

**"it changed since the scan; scan again"** or **"it changed since it was chosen."** The item is no longer what
you saw. Scan again, look at it, and select it again.

**"something in it changed since the scan; scan again."** A download or temporary file has newer content than
the scan saw. Scan again and look before selecting it.

**"there is no Trash on this disk."** Choose **Delete permanently**.

**"Permission denied" for something in `/var/tmp`.** It belongs to another user. Use **Delete … as
administrator…** at the end of the review.

**"No other copy of … is left that is unchanged."** A duplicate was changed or removed after the search. Search
again.

**"Not authorized, so nothing was done."** The password prompt was closed.

**"The administrator password was not accepted or could not be asked for."** The password was not accepted, your account is
not allowed, or no polkit agent is running in your session.

**"The helper program … was not found."** The package is incomplete; install it again.

**"Previews need the Previewer app."** Install
[cosmic-ext-previewer](https://github.com/kuiperbelt-dev/cosmic-ext-previewer), or use **Open**.

**No thumbnails for videos or PDFs.** Install `bubblewrap` and a thumbnailer for that file type. Thumbnail
programs run only inside `bubblewrap`.
