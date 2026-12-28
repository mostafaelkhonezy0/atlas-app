# Atlas 0.1.1

A file manager for **Windows 10 and 11, 64-bit (x64)**.

Trying it takes one step: download the portable build, unzip it anywhere, and run `Atlas.exe`. Nothing is installed.

| File | What it is | Who it is for | How it differs from the others |
| --- | --- | --- | --- |
| `Atlas-win-Setup.exe` | The Windows installer. It installs Atlas, adds it to the Start menu, and keeps it up to date from then on. | Most people. If you want Atlas installed like any other program, this is the one. | The only file that installs anything. |
| `Atlas-win-Portable.zip` | The portable build: the program and its parts in one folder, with a `.portable` marker that keeps Atlas's settings and data beside the program instead of in your user profile. | Anyone who wants to try Atlas first, or carry it on a USB stick without touching the system. | Nothing is installed and nothing is written outside its folder. Delete the folder and it is gone. |
| `Atlas-0.1.1-full.nupkg` | The update package: the same program in the form the updater reads. | Nobody, by hand. | Not runnable and not installable. The installer or the updater uses it to move to this version. |
| `releases.win.json`, `assets.win.json`, `RELEASES` | The update feed's data: which version exists, its size, and its hashes. | The updater, and anyone hosting the feed. | Data files, not programs. |
| `LICENSE`, `LICENSE-LUCIDE`, `THIRD-PARTY-NOTICES.md` | Atlas's MIT licence, the ISC notice for the Lucide icons it compiles in, and the list of the third-party work it carries. | Everyone who uses or redistributes Atlas. | Text. Both packages carry them as well. |

## Requirements

- Windows 10 or Windows 11, 64-bit.
- No runtime to install: the portable build runs from its folder.

## What Atlas is

A file manager for Windows: a flat, opaque interface with no blur, no glass, no gradients and no shadows; a sidebar of Quick access folders and drives; tabs; a preview pane; and English and Arabic throughout, right to left included.

## Licence

MIT, see `LICENSE`. Atlas carries third-party work under its own licences: `THIRD-PARTY-NOTICES.md` lists it, and the Lucide icons carry their ISC notice in `LICENSE-LUCIDE`.
