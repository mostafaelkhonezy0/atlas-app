<p align="center"><img src="docs/logo.png" width="104" alt="Freezer"></p>

<h1 align="center">Freezer</h1>

<p align="center">A fast file manager for Windows, written in Rust.</p>

<table align="center">
  <tr>
    <td align="center">
      <a href="https://github.com/mostafaelkhonezy0/freezer-app/releases/download/freezer-test-2026-12-30b/Freezer-win-Setup.exe"><img src="docs/download-setup.svg" width="280" alt="Download setup"></a><br>
      <sub>Setup · 55 MB · 0.9.9</sub>
    </td>
    <td width="12"></td>
    <td align="center">
      <a href="https://github.com/mostafaelkhonezy0/freezer-app/releases/download/freezer-test-2026-12-30b/Freezer-win.msi"><img src="docs/download-installer.svg" width="280" alt="Download installer"></a><br>
      <sub>Installer · 44 MB · 0.9.9</sub>
    </td>
    <td width="12"></td>
    <td align="center">
      <a href="https://github.com/mostafaelkhonezy0/freezer-app/releases/download/freezer-test-2026-12-30b/Freezer-win-Portable.zip"><img src="docs/download-portable.svg" width="280" alt="Download portable"></a><br>
      <sub>Portable · 48 MB · 0.9.9</sub>
    </td>
  </tr>
</table>

<p align="center">Windows 10 or 11, 64-bit.</p>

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

Pictures of the program are on their way: they are taken from the build itself, on a Windows machine, so what
is shown is what ships.
