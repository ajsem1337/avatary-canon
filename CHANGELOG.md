# Changelog

## 1.0.0 — 2026-12-07

`avatary-canon` is one Rust program instead of a Python script with Pillow.
Python, Pillow and system fonts are no longer needed; prebuilt binaries for
Linux and Windows (x86_64) come with each GitHub Release and its `SHA256SUMS`.

### Changed

- `avatary-canon --user mc [--outdir DIR]` replaces
  `python tworzenie_avatarow.py`. Initials, file names, the background color,
  black or white text, image size and format, the printed path and exit codes
  are unchanged.
- The font, DejaVu Sans Bold 2.37, is built into the program instead of being
  looked up among system fonts, so avatars no longer depend on the computer.
  Letters can differ by a pixel or two from images made by 1.x.
- Text is centered on its exact outline; 1.x could be up to a few pixels off.

### Added

- `--font-license` shows the license of the embedded font.

## Python script

The earlier Python version is kept, unmaintained, on the
[`legacy-python`](https://github.com/ajsem1337/avatary-canon/tree/legacy-python) branch.
