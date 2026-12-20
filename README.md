# Avatars from initials

![Made with AI](https://raw.githubusercontent.com/ajsem1337/ajsem1337/main/assets/made-with-ai.svg)
[![CI](https://img.shields.io/github/actions/workflow/status/ajsem1337/avatary-canon/tests.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=F2C9DC&label=CI&labelColor=161B22)](https://github.com/ajsem1337/avatary-canon/actions/workflows/tests.yml)

A local program that creates 256 × 256 px PNG avatars from initials, for
example for printer user profiles, without accounts or external services. One
program for Linux and Windows with its own font: the same initials give the
same image on every computer.

Version 1.0 replaces the Python script, which stays unmaintained on the
[`legacy-python`](https://github.com/ajsem1337/avatary-canon/tree/legacy-python)
branch. Changes: [CHANGELOG.md](CHANGELOG.md).

## Installation

Download the archive for your system from
[GitHub Releases](https://github.com/ajsem1337/avatary-canon/releases) together
with `SHA256SUMS`, check it and unpack it. Nothing else is needed: no Python,
libraries or installed fonts.

Linux:

```sh
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf avatary-canon-*-x86_64-linux.tar.gz
./avatary-canon-*-x86_64-linux/avatary-canon --user mc
```

Windows (PowerShell):

```powershell
Get-FileHash .\avatary-canon-*-x86_64-windows.zip   # compare with SHA256SUMS
Expand-Archive .\avatary-canon-*-x86_64-windows.zip -DestinationPath .
.\avatary-canon-1.0.0-x86_64-windows\avatary-canon.exe --user mc
```

The program prints the path to the generated file:

```text
avatary/etg_MC.png
```

Windows paths use the `\` separator. The Linux binary is statically linked and
runs on any x86_64 distribution.

## Usage

```sh
avatary-canon --user "łż"
avatary-canon --user mc --outdir "gotowe awatary"
avatary-canon --help
```

| Argument | Purpose |
| --- | --- |
| `--user` | Required. Text used to generate the initials. |
| `--outdir` | Output directory, defaulting to `avatary`. Created automatically. |
| `--font-license` | Shows the license of the embedded font. |

The output directory is relative to the terminal's current directory.
The filename is `etg_<INICJAŁY>.png`, where `<INICJAŁY>` means the uppercase initials.
**An existing file with that name is overwritten without prompting.**

## How avatars are generated

- Text is converted to uppercase. Spaces and non-alphanumeric characters are
  removed, and the first two characters are kept. `m-c` produces `MC`; `7` produces `7`.
- The program does not extract initials from full names: `Jan Kowalski` produces `JA`.
- Equivalent Unicode representations are normalized (NFC) before filtering
  characters, so `ż` typed as `z` plus a combining dot gives `Ż`.
- The background color comes from a SHA-256 hash of the initials. The same initials
  produce the same background.
- Text is black or white, whichever gives greater
  [contrast against the background](https://www.w3.org/WAI/WCAG21/Understanding/contrast-minimum).
- The initials are centered on the canvas and as large as fits.
- Images are saved as RGB PNGs without transparency.

The font is [DejaVu Sans Bold](https://dejavu-fonts.github.io/) 2.37, built
into the program. It covers Polish and other Latin, Greek and Cyrillic letters;
characters it lacks (for example Chinese) are drawn as an empty box. Its
license is in [`fonts/LICENSE-DejaVu`](fonts/LICENSE-DejaVu), in the release
archives and behind `--font-license`.
The font keeps its own license; the rest of the project is MIT-licensed
([`LICENSE`](LICENSE)).

## Errors

Exit code `0` means success; `2` means invalid arguments or no letters/digits in
`--user`; `1` means the directory or file could not be written. Check the error
message, directory path and write permissions.

## Development

```sh
cargo test
cargo build --release   # target/release/avatary-canon
```

Tests cover initials normalization, colors and contrast, text centering and
fitting, the PNG file and CLI behavior, including overwrites and write errors.

Releases: pushing a `vX.Y.Z` tag that matches `Cargo.toml` makes GitHub Actions
test and build the Linux and Windows binaries and create a **draft** release
with the archives and `SHA256SUMS`; nothing is public until it is published.

---

<p align="center"><sub>Built by <a href="https://github.com/ajsem1337">ajsem</a> with AI assistance.</sub></p>
