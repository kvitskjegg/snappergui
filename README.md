# SnapperGUI

<img src="assets/snappergui.svg" alt="SnapperGUI icon" width="96" align="right">

A modern graphical frontend for **Snapper**, built with Rust and Slint as part of the [Linux Desktop Tools](https://linuxdesktoptools.rf.gd) collection.

View, create and manage filesystem snapshots without using the command line.

[![Version](https://img.shields.io/badge/version-2.0.0--beta.1-4caf50)](https://github.com/kvitskjegg/snappergui)
[![License](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)
[![OBS builds](https://img.shields.io/badge/OBS-build_results-73ba25)](https://build.opensuse.org/package/show/home:bjarte_k/snappergui)

## Download

**Current version: 2.0.0-beta.1**

Prebuilt RPM packages are offered through the [openSUSE Build Service (OBS)](https://build.opensuse.org/package/show/home:bjarte_k/snappergui). Choose your distribution and architecture.

| Distribution | Architectures | Download |
| --- | --- | --- |
| openSUSE Tumbleweed | x86_64, i586 | [RPM packages](https://download.opensuse.org/repositories/home:/bjarte_k/openSUSE_Tumbleweed/) |
| openSUSE Slowroll | x86_64, i586 | [RPM packages](https://download.opensuse.org/repositories/home:/bjarte_k/openSUSE_Slowroll/) |
| openSUSE Leap 16.0 | x86_64, aarch64 | [RPM packages](https://download.opensuse.org/repositories/home:/bjarte_k/16.0/) |
| openSUSE Leap 16.1 | x86_64, aarch64 | [RPM packages](https://download.opensuse.org/repositories/home:/bjarte_k/16.1/) |
| Fedora 44 | x86_64, aarch64 | [RPM packages](https://download.opensuse.org/repositories/home:/bjarte_k/Fedora_44/) |
| Fedora 45 | x86_64, aarch64 | [RPM packages](https://download.opensuse.org/repositories/home:/bjarte_k/Fedora_45/) |

[**Installation instructions from OBS**](https://software.opensuse.org/download.html?project=home%3Abjarte_k&package=snappergui)

All 12 RPM builds for these targets succeeded on OBS for this beta. Successful builds do not by themselves establish runtime compatibility on every target. Packages for Debian and Ubuntu are planned.

### Install a downloaded RPM

Download the RPM for your distribution and architecture. In the directory containing the downloaded SnapperGUI RPM (only the appropriate package), run:

**openSUSE:**
```bash
sudo zypper install ./snappergui-*.rpm
```

**Fedora:**
```bash
sudo dnf install ./snappergui-*.rpm
```

Or follow the OBS installation instructions to add the repository for your distribution and receive updates.

Launch **SnapperGUI** from your application menu or run `snappergui` as your normal user. Do not run the GUI with sudo.

### Requirements

- A working Snapper installation with at least one configured filesystem or subvolume.
- A graphical Linux session with a working Polkit authentication agent for administrative operations.
- SnapperGUI manages existing Snapper configurations; it does not configure Btrfs, create a Snapper configuration, or enable system rollback.

## Features

- Automatic discovery of available Snapper configurations (root, home and others).
- List, search and sort snapshots by ID.
- View snapshot type, date, user, cleanup algorithm, used space and description.
- Create manual single snapshots.
- Select multiple snapshots and delete them after explicit confirmation.
- Protect the current filesystem, active/default snapshots and snapshots marked important.
- Require both members of an existing pre/post pair to be selected for deletion.
- Four themes: Green, Purple, Light and Black.
- Remember theme and window size.
- Responsive background operations with an animated status indicator.
- Safe demo mode with fictional snapshots.

## Safety and availability

SnapperGUI uses a restricted root-owned helper and Polkit authentication. The helper accepts only configuration listing, snapshot listing, creation and deletion, validates arguments, and checks protection metadata again before deletion.

Deletion is permanent. Filesystem snapshots are not a substitute for independent backups. Used space is information reported by Snapper; it is not a promise of how much space deletion will reclaim.

The project is currently in beta. Listing, selection, creation, deletion of a test snapshot, theme and window persistence were tested by the maintainer on openSUSE Tumbleweed under KDE Plasma Wayland. Rollback, restoring individual files, snapshot comparison and editing cleanup configuration are not available in this version.

## Build from source

On openSUSE Tumbleweed, install the necessary toolchain and development packages:

```bash
sudo zypper install rust cargo gcc pkg-config fontconfig-devel libxkbcommon-devel wayland-devel
git clone https://github.com/kvitskjegg/snappergui.git
cd snappergui
cargo build --release --locked
cargo test --lib --locked
```

The project uses Slint 1.13.1 and includes Cargo.lock to preserve dependency resolution.

### Try the application safely

```bash
./target/release/snappergui --demo
```

Demo mode uses sample data in memory and never calls the real Snapper backend. To try listing real snapshots without the installed helper, run `./target/release/snappergui` as your regular user; available configurations depend on permissions.

### Local development installation

Prefer the distribution RPMs for normal use. To install a locally built executable and its restricted Polkit helper, review and run:

```bash
./install-local.sh
```

Do not mix local development and RPM installations: a copy in `/usr/local/bin` may shadow the packaged `/usr/bin/snappergui`. Do not remove files owned by an installed RPM.

## Packaging

The supplied RPM spec supports openSUSE and Fedora. Run `./prepare-obs.sh` to generate the source archive containing Cargo.lock, the vendored dependencies archive and the spec file in `../obs-output`. OBS uses offline, locked Cargo builds.

The RPM name and executable remain `snappergui`. The RPM version uses `2.0.0~beta.1` to sort prereleases before `2.0.0`.

## Settings

Theme and logical window dimensions are saved when closing the application in `$XDG_CONFIG_HOME/snappergui/settings.conf` (default: `~/.config/snappergui/settings.conf`). Demo settings use a separate `demo-settings.conf`. No snapshot selections or administrator credentials are saved.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

**Part of [Linux Desktop Tools](https://linuxdesktoptools.rf.gd).**
