<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/header-dark-2.png">
    <img src="docs/header-light-2.png" width="400" alt="Freezer">
  </picture>
</p>

<p align="center"><sub>A fast file manager for Windows, written in Rust.</sub></p>

<p align="center">
  <a href="https://github.com/mostafaelkhonezy0/freezer-app/releases/download/freezer-test-2026-12-30b/Freezer-win-Setup.exe"><img src="docs/btn-setup-3.svg" width="250" alt="Download setup"></a>
  &nbsp;
  <a href="https://github.com/mostafaelkhonezy0/freezer-app/releases/download/freezer-test-2026-12-30b/Freezer-win.msi"><img src="docs/btn-installer-3.svg" width="250" alt="Download installer"></a>
  &nbsp;
  <a href="https://github.com/mostafaelkhonezy0/freezer-app/releases/download/freezer-test-2026-12-30b/Freezer-win-Portable.zip"><img src="docs/btn-portable-3.svg" width="250" alt="Download portable"></a>
</p>

<p align="center">Windows 10 or 11, 64-bit.</p>

## Two versions

**Freezer for Windows** is the file manager described below.

**Freezer for Android** is the same folder in your pocket: files you drop into the shared folder show
up on the computer, and the other way round. It wears the same icon, the same greys and the same
IBM Plex Sans. It lives in [`android/`](android/) and is at its first screen, the shared folder; the
sync behind it is what comes next.

## What it does

- **Quick access**: pinned folders and recent files on one page.
- **Tabs and panes**: split the window, open a folder in a new tab, come back to the last session.
- **A side pane that reads the file**: pictures, PDF, Word, Excel, PowerPoint, OpenDocument, CSV, Markdown,
  code with line numbers, the contents of an archive, and audio and video with their length. A type it cannot
  read says so instead of standing empty.
- **Search**: by name as you type, and by meaning when an AI key is set.
- **A Dock**: an optional bar for the desktop: running windows, pinned programs, a tray area, a Start panel.
- **One look**: a light 1 px outline, no shadows, no transparency, no blur. Light and dark, following Windows
  when asked. IBM Plex Sans and IBM Plex Sans Arabic are built in.
- **Updates**: Freezer checks its own release page, downloads in the background and installs on restart.

## Download

Two ways, both on the [releases page](https://github.com/mostafaelkhonezy0/freezer-app/releases):

| File | What it is |
| --- | --- |
| `Freezer-win.msi` | The installer (Windows Installer, per-user: no administrator prompt) |
| `Freezer-win-Setup.exe` | The same install as a single setup program |
| `Freezer-win-Portable.zip` | No install: unpack and run `Freezer.exe` |

## Build from source

Rust (stable), the Visual Studio C++ build tools and the Windows SDK are needed; on Windows the MSVC
toolchain is the one to use.

```powershell
git clone https://github.com/mostafaelkhonezy0/freezer-app.git
cd freezer-app
cargo build --release -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher
```

The programs land in `target\release`: `Freezer.exe`, `Freezer-shellguard.exe`, `Freezer-launcher.exe`,
`Freezer-open.exe`, `Freezer-elevated.exe`, `directlook.exe` and `atlas_dialog.dll`. Keep them in one folder:
the file manager loads the dialog library and starts the guard from beside itself.

For a build to try (a debug one is slower and shows the same interface):

```powershell
cargo run -p rf-app --release -- C:\Users
```

Settings live in `%APPDATA%\Freezer`; `RUSTYFILES_CONFIG_DIR` points a build at another folder, so a test copy
never touches the real one.

## Languages

The interface is English. IBM Plex Sans, IBM Plex Sans Arabic and the interface's own display face ship with it,
so Arabic file names are drawn in the same family as the rest.

## Licence

MIT. See [LICENSE](LICENSE). Third-party components and their licences are listed in
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md): the fonts (SIL OFL 1.1), the icon set (ISC), and the crates
the program is built from.

## Screenshots

The window, with the folder on the left and the side pane on the right:

![The window](docs/screenshots/main-window.png)

Quick access, pinned folders and recent files on one page:

![Quick access](docs/screenshots/quick-access.png)

Settings, twelve categories and their pages:

![Settings](docs/screenshots/settings.png)

The side pane reading a Word document:

![The side pane](docs/screenshots/preview.png)

The Dock, with the Windows taskbar out of the way:

![The Dock](docs/screenshots/dock.png)

Every picture is taken from the build itself, on a Windows machine, by the same job that ships it.
