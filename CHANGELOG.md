# Deepspace changelog

## 0.1.7 (2026-12-31)

- The rings of a new scan grow outward from the middle.
- The chart is drawn by the graphics card, so it stays smooth on large screens.

## 0.1.6 (2026-12-30)

- Buttons and spacing follow the density set in COSMIC.
- Problems are written to the system log.

## 0.1.5 (2026-12-27)

- Messages in plain words.
- New icon color, and a new app ID. A dock pin and a choice to open folders with Deepspace keep working.
- Duplicates inside source code projects are listed, but no longer selected for you. Their rows say so.
- A stopped scan says that its sizes are incomplete, with "Scan again".
- Menus are at the left of the window top: File, Edit and View, with each entry's key.
- Keyboard shortcuts and About open beside the page where there is room.
- The list of pages is a sidebar like COSMIC's own, and can be reached with Tab.
- Search files with Ctrl+F; a narrow window shows a magnifier.
- Ctrl+Z puts back the latest move to the Trash, Ctrl+O opens a folder, Ctrl+Q quits.
- The remove buttons in the review are shorter, so their text is no longer cut in a narrow window.
- About has a link to send feedback.
- Scanning from the start page no longer ends the program in a window 650 or more wide.
- After a new scan, an item that changed since you selected it is no longer selected.
- When only part of a folder is deleted, the dialog says how many files are gone, and the sizes follow.
- Empty Trash asks about what is in the Trash now, and deletes only that.
- "Trash emptied" is only said when it is; otherwise the dialog says what was left and why.
- On the Trash list the keys no longer select the whole Trash.
- What grew leaves out changes under 10 MB.
- A file with several names is counted once, always under the same one, and the lists say so.
- Deleting one name of such a file keeps its size in the totals, and Duplicates no longer says such a copy frees space.
- The message after deleting no longer covers the selection bar.
- Clear during a new scan also clears the selection waiting for it.
- "Freed" counts only space that became free: nothing for a file that has another name (hard link).
- What is moved to the Trash stays in the total and shows under Cleanup at once. The message says to empty the Trash to free the space.
- A folder you can't open says so and has a lock in the list; the note about it leads there.
- Folders where other disks or shares are mounted are listed as "Other disk"; pressing one scans it.
- Marked items stay marked through "Scan again" and a scan of the folder above.
- A right-click opens a menu: Open, Show in Files, Copy the path and Select for deleting. It no longer marks at once.
- Folders that hold your apps' settings and data (.config, .local, .var) say so, in the panel and before deleting.
- Deleting a big folder counts the files as they go, and Stop works inside the folder.
- After Undo the message says how many items were put back.
- Deleted items leave the search results.
- When something can't be deleted, the title says how many, the reasons are plain, and nothing empty is left in the Trash.
- The arrow keys and Delete work on every list. In the Overview, Delete with no row selected picks the open folder.
- The path stays on one line, with the open folder's name whole.
- One set of words: you select items, then delete them. A group with nothing selected no longer says "0 picked".
- The Trash group on Cleanup lists what is in the Trash and has Empty Trash….
- The file type key gives each type's size, and wide parts of the bar carry their name.
- Sizes are in KB, MB and GB, as in COSMIC Files.
- During a scan the other pages show its progress.
- The line under the list says when the scan was made, in place of how long it took; "Size on disk" no longer looks like a link.
- "Clear" shows only when a filter is set.
- A folder that is gone says so, and the start page still lists the disks.
- The Edit menu can show the open folder in Files and copy its path.
- What grew shows its list without repeating it as bars.
- "Choose a folder…" on the start page stays in view however many places are listed.
- The middle of the chart always gives the folder's size.
- A folder of many small items says how many on its ring.
- On Fedora, the cleanup commands include dnf's: old kernels and downloaded packages.

## 0.1.4 (2026-12-27)

- Duplicates no longer looks in the Trash. Before, it could keep an older copy there and mark your only other copy for deletion.
- When every copy of a file was picked before the search, one is unpicked, and the app says so.

## 0.1.3 (2026-12-25)

- Keeps running when its log cannot be written.
- A removal with no problems shows a short message instead of a window. Moving to the Trash can be undone there.
- Enter moves to the Trash and closes the result, and never deletes. Escape goes back one step.
- Arrow keys, Enter and Delete no longer act on the list behind a dialog.
- "Freed" is said only for files that were really deleted.
- A file that could not be moved to the Trash shows a plain reason.
- About says "Source code".

## 0.1.2 (2026-12-24)

- Voice typing and input methods such as Fcitx can write in the text fields.
- The package now includes the licenses of the fonts built into it.

## 0.1.1 (2026-12-22)

- A file that changed since the scan is not removed, nor is a download or temporary folder with changes inside.
- Old downloads counts a folder as old only when nothing inside it changed for 90 days, and follows the Downloads folder set for your account.
- Emptying the Trash keeps the Trash folder, and items in a Trash are offered only permanent deletion.
- Other users' files in shared folders such as `/var/tmp` can be deleted as administrator.
- Closing the window finishes the removal under way first, and no longer risks a crash.
- Narrow windows keep every page reachable from a button in the header.
- The journal command is shown with `sudo`.
- The log no longer names files or folders.
- A menu with About Deepspace and a list of keyboard shortcuts (Ctrl+?).
- New user manual.

## 0.1.0 (2026-12-21)

- First release: a sunburst chart and a treemap of a folder or disk, cleanup suggestions, largest and old files, duplicates, search by name, and what grew since the last scan.
