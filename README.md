# SnapperGUI

SnapperGUI is a graphical frontend for Snapper, part of **Linux Desktop Tools**.
Version **2.0.0-beta.1** is the first beta of the Rust/Slint rewrite.
It retains the functionality tested in alpha.2 on openSUSE Tumbleweed under KDE
Plasma Wayland, with consistent SnapperGUI naming and OBS packaging preparation.

## Changes in 2.0.0-beta.1

- Consistent SnapperGUI branding and version metadata.
- Retain the existing snappergui RPM package, command and AppStream ID.
- Explicit source manifest for reproducible OBS preparation; no build outputs or local settings in the source archive.
- No new snapshot-management features.

## Changes in 2.0.0-alpha.2

- Standard Slint 1.13.1 configuration, rather than forcing the Winit software renderer.
- Custom scrollbar and clear graphical multi-selection checkboxes.
- Larger animated working indicator, highlighted status area and single status message.
- Explicit build-script dependency tracking for both Slint files and the icon.
- Remember the selected theme and logical window dimensions on normal close.
- Demo appearance preferences are kept separate from the real application's preferences.

## Features

- Discover Snapper configurations, including root and home when configured.
- List, search and sort snapshots by ID.
- Inspect type, date, owner, cleanup algorithm, used space and description.
- Create manual single snapshots and select multiple snapshots for deletion.
- Explicit confirmation before deletion; protect the current filesystem, active/default snapshots and snapshots marked important.
- Require both members of an existing pre/post pair to be selected for deletion.
- Green, purple, light and black themes shared with Linux Desktop Tools.
- Background command execution, status feedback and a safe demo mode.
- Administrator access through a narrow root-owned Polkit helper.

This is a **beta source release**. The preceding alpha versions were built and
tested by the project owner on openSUSE Tumbleweed under Wayland, including
listing, selecting, creating and deleting a test snapshot, and restoring the
theme and window dimensions. The beta still requires a fresh local build and
OBS build verification. Test on a disposable Btrfs system before using snapshot
modifications on important data. Filesystem snapshots are not a substitute for
independent backups.

## Build and try

On openSUSE Tumbleweed, install Rust/Cargo, a C compiler and the development
packages needed by Slint's standard desktop backend:

```bash
sudo zypper install rust cargo gcc pkg-config fontconfig-devel libxkbcommon-devel wayland-devel
./build-local.sh
./target/release/snappergui --demo
```

The first build downloads dependencies. The project pins Slint 1.13.1 with its standard feature set.
The demo contains fictional root and home configurations and supports creating
and deleting mock snapshots only in memory.

Theme and window dimensions are saved on normal close in
`$XDG_CONFIG_HOME/snappergui/settings.conf` (default: `~/.config/snappergui/settings.conf`).
Demo mode uses `demo-settings.conf` in the same directory. No snapshot IDs, admin
authorizations or other Snapper state are saved in these settings.

To try real **read-only** operations as your normal user:

```bash
./target/release/snappergui
```

A working Snapper installation is required. List access depends on Snapper's
configuration and permissions; a regular user may see only some configurations
or receive a permission error.

## Local installation

For full access, build an RPM or install the executable and privileged helper with
the provided script. Review the source and test demo mode first. The script
installs the application in /usr/local and the root-owned helper in /usr/libexec.

```bash
./install-local.sh
snappergui
```

Do not use both this local installation and an RPM installation at the same time.
If upgrading from a local development install, check `type -a snappergui`:
a /usr/local/bin copy may shadow the packaged /usr/bin/snappergui.
Do not remove any helper owned by an RPM.
Run the main program as a regular user, never with sudo. The packaged Polkit
action permits authentication for the active local administrator; the desktop
session must have a working Polkit agent. Polkit may briefly cache authorization.
The helper accepts only configs/list/create/delete, validates arguments and
re-reads snapshot metadata immediately before a deletion. It does not execute a
shell and does not support rollback or arbitrary commands.

## Building for OBS

The supplied spec uses offline Cargo builds and an accompanying vendor archive.
With network access on the development machine:

```bash
./prepare-obs.sh
```

This creates a Cargo.lock (if absent), a source tarball containing it,
a vendor.tar.gz, and a spec file in ../obs-output. Add those three files
to the existing home:bjarte_k/snappergui OBS package. Remove superseded source
archives from the OBS checkout before committing. Keep the original package name. The spec version uses 2.0.0~beta.1 so RPM sorts it below 2.0.0 and above 2.0.0~alpha.2.
The original package's architecture-independent build is replaced by an
architecture-specific native build. Test on each desired OBS target; Slint's
Rust compiler requirements may differ across distributions.

## Testing checklist

1. Run the unit tests (`cargo test --lib`).
2. Launch demo mode and switch all four themes and configurations.
3. Search and sort snapshots, create a sample snapshot, select and deselect rows.
4. Verify that current, active/default and important snapshots cannot be selected.
5. Try deleting one member of a pre/post pair (must be rejected); then select both.
6. Verify cancel leaves the demo snapshots intact; confirm deletion and verify the list reloads.
7. On a disposable openSUSE Btrfs VM, test Polkit prompt, denied authentication,
   actual create and delete of test snapshots and errors from Snapper.
8. Verify configuration discovery for systems without a home config and no configs.
9. Change the theme and resize the window, close it normally and relaunch to verify that both settings are restored.

The unit tests cover CSV quoting, multiline descriptions, duplicate IDs,
protected snapshots, pre/post pairing and settings parsing. No real Snapper command is used by the
unit tests or demo. Used space is per-snapshot information from Snapper, not a
guarantee of bytes that deletion will reclaim. A fresh list helps avoid stale
data; Snapper remains responsible for enforcing filesystem constraints.

## Limitations

No rollback, file restoration, snapshot comparison or cleanup configuration in this beta. Do not rely on this frontend for
transactional rollback. A missing or unknown active/default flag prevents
deletion. The application requires a Snapper release supporting CSV output and
the selected columns.

## License

GPL-3.0-or-later. The existing application icon is retained.

https://linuxdesktoptools.rf.gd
