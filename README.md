<img src="https://raw.githubusercontent.com/kuiperbelt-dev/cosmic-ext-deepspace/main/res/dev.kuiperbelt.Deepspace.svg" alt="" width="96" align="right">

# Deepspace

A disk usage and cleanup tool. Charts show what fills your disks, and it finds caches, old downloads, duplicates and what grew since last time.

[Manual](https://github.com/kuiperbelt-dev/cosmic-ext-deepspace/blob/main/docs/MANUAL.md) · [kuiperbelt.dev/deepspace](https://kuiperbelt.dev/deepspace/) · [What's new](https://github.com/kuiperbelt-dev/cosmic-ext-deepspace/blob/main/CHANGELOG.md)

![A folder as a ring chart beside its largest items](https://raw.githubusercontent.com/kuiperbelt-dev/cosmic-ext-deepspace/main/docs/images/overview.png)

It suggests what you can probably do without: caches, build folders, old downloads and what removed Flatpak apps left behind. Nothing goes away until you've picked it and seen the list.

## Install

For Pop!_OS, Ubuntu 24.04 or newer, Debian 13, and Fedora 44 and 45, on 64-bit Intel and AMD processors. Deepspace is made for COSMIC.

On Pop!_OS, Ubuntu and Debian, add my package source once, and you get updates with the rest of your system:

```sh
wget https://apt.kuiperbelt.dev/kuiperbelt-archive.deb
sudo apt install ./kuiperbelt-archive.deb
sudo apt update
sudo apt install cosmic-ext-deepspace
```

After that all my apps are in COSMIC Store too.

On Fedora:

```sh
sudo curl -Lo /etc/yum.repos.d/kuiperbelt.repo \
  https://dnf.kuiperbelt.dev/kuiperbelt.repo
sudo dnf install cosmic-ext-deepspace
```

To install without the package source, download the `.deb` from the [releases page](https://github.com/kuiperbelt-dev/cosmic-ext-deepspace/releases), open a terminal in that folder and run `sudo apt install ./cosmic-ext-deepspace_*_amd64.deb`. The Fedora `.rpm` is on the same page.

If you also install [Previewer](https://github.com/kuiperbelt-dev/cosmic-ext-previewer), you can look into a file before you delete it.

## First steps

Open Deepspace and click a disk or your home folder. Click a folder in the chart to go into it, and the middle of the chart to go back up.

Select what you want gone with the tick boxes or the Delete key, then press **Review…**. **Move to Trash** can be undone. The space comes back when you empty the Trash, or right away if you choose **Delete permanently…**.

**Cleanup** in the sidebar has the suggestions. [The manual](https://github.com/kuiperbelt-dev/cosmic-ext-deepspace/blob/main/docs/MANUAL.md#cleanup) says exactly what each group is, so have a look before you select all of one. Ctrl+? lists the keys.

## Known limits

- Cleanup and Duplicates only look inside the folder you scanned.
- Some things are better removed by the program that made them, such as Docker images or old kernels. Deepspace shows you the command and leaves running it to you.
- System folders can't be deleted, not even as administrator.
- No packages for ARM.
- English only.

## Privacy and files

Deepspace doesn't collect anything and makes no network connections.

| Where | What |
|---|---|
| `~/.local/state/deepspace/history/` | Folder names and sizes from the last ten scans of each folder |
| `~/.local/state/deepspace/recents.json` | The folders you scanned last |
| `~/.local/state/deepspace/prefs.json` | Settings |

It asks for the administrator password when you scan or delete something your account isn't allowed to.

## Build it yourself

You need a current stable [Rust](https://rustup.rs) and these packages:

```sh
sudo apt install build-essential just pkg-config libxkbcommon-dev libwayland-dev
git clone https://github.com/kuiperbelt-dev/cosmic-ext-deepspace
cd cosmic-ext-deepspace
just build-release
sudo just install
```

## Feedback and contributing

My apps don't phone home, so I only know what you tell me. What broke, what's missing, what gets on your nerves? [Send feedback](https://kuiperbelt.dev/feedback/) or open an [issue](https://github.com/kuiperbelt-dev/cosmic-ext-deepspace/issues). Tell me if you like something, too.

If you like to tinker, it's all here. Take Deepspace apart, build your own version, send me a pull request. [docs/DESIGN.md](https://github.com/kuiperbelt-dev/cosmic-ext-deepspace/blob/main/docs/DESIGN.md) explains how it works inside.

## License

[GPL-3.0-or-later](https://github.com/kuiperbelt-dev/cosmic-ext-deepspace/blob/main/LICENSE). [THIRD-PARTY-LICENSES.md](https://github.com/kuiperbelt-dev/cosmic-ext-deepspace/blob/main/THIRD-PARTY-LICENSES.md) lists everything built into it.

COSMIC is a trademark of System76, Inc. Deepspace is an independent project and is not affiliated with or endorsed by System76.

This project was written with substantial help from AI coding tools, and reviewed and tested by a human.
