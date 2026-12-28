# For AI coding agents working on Atlas

Short rules for a tool that writes code here, and for the person driving it. The human version is
[CONTRIBUTING.md](CONTRIBUTING.md); where the two differ, this file is the stricter one.

## Before you write anything

1. **Read `DESIGN.md`** at the root, and `docs/design-system.html` beside it. They are the authority for every
   visual decision; where this file and those disagree, they win.
2. **Read `docs/build-day.md`** for the state of the work: what is done, what waits for a build and why, and the
   symptoms that mean a change broke something.
3. **Work from `main`.** Name the repository in full in commands; do not rely on a remote called `origin`.

## How a change is judged

- A green build on GitHub Actions (`.github/workflows/`). Nothing else counts as done.
- `scripts/check-ds.sh` must pass: a screen calls the shared element in `crates/rf-app/src/design/`, it never draws
  a button, a row, a card, a switch or a slider itself.
- `scripts/i18n_check.py` must exit 0 for all locale files. A changed Turkish string is a new id, so every locale
  file moves in the same commit, and Arabic must never miss a key.

## Things that will be refused

- Transparency, blur, gradients, shadows or glass anywhere: Atlas is solid, with one 1 px hairline.
- A second copy of a control that already exists in the design system.
- A release, a tag or a public announcement made without the maintainer's word.
- Secrets in the tree: no tokens, no keys, no `.env`, no paths to a credential store. If you need one to run
  something, it does not belong in the repository.

## Writing code here

- The code is written for the next person: comments say why, not what.
- Prefer one honest name over a general one. `settings_row` is a settings row; a card that only the Dock uses is the
  Dock's card.
- When you cannot verify something (no compiler, no Windows machine), say so in `docs/build-day.md` and leave the
  step for a build rather than guessing.
