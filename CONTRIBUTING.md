# Contributing to Atlas

Thanks for wanting to help. Atlas is a file manager for Windows, written in Rust. This file says what makes a
change easy to take.

## Before you write code

- **Read `DESIGN.md`** at the repository root. It is the interface's rule book: no transparency, no blur, no
  gradients, no shadows, one radius, one motion. A change that draws a control by hand instead of using the shared
  one in `crates/rf-app/src/design/` is not taken, however good it looks on its own.
- **Read `docs/build-day.md`** if you are picking up work that was written without a build: it lists what is
  finished, what is waiting for one, and the symptoms that mean something broke.

## Building

The Windows build runs on GitHub Actions (`.github/workflows/`). A pull request gets the quick build; the release
workflow makes the portable zip. Nothing needs to be installed locally to open a pull request, and a green build is
what a change is judged by.

If you build on your own machine, `cargo build --release --target x86_64-pc-windows-msvc` is the whole story.

## Checks that run before a build

- `scripts/check-ds.sh` - fails when a screen draws a design-system element itself instead of calling the shared one.
- `scripts/i18n_check.py` - the locale files against the source texts. It must exit 0 for all of them.
- `scripts/check.sh <file.rs> ...` - a syntax gate for a machine with no compiler.

## Translations

`crates/rf-app/locales/` holds one file per language. A text's id is the hash of its Turkish source, so changing a
Turkish string makes a new id: every locale file moves in the same commit, and no language may be left missing a key.

## Reporting a bug

Open an issue with what you did, what happened, and what you expected. A screenshot and the Atlas version
(Settings > About) make it twice as quick to fix.

## Security problems

Never in public. See [SECURITY.md](SECURITY.md).
