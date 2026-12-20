# Avatars from initials

![Made with AI](https://raw.githubusercontent.com/ajsem1337/ajsem1337/main/assets/made-with-ai.svg)
[![CI](https://img.shields.io/github/actions/workflow/status/ajsem1337/avatary-canon/tests.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=F2C9DC&label=CI&labelColor=161B22)](https://github.com/ajsem1337/avatary-canon/actions/workflows/tests.yml)

Creates 256 × 256 px PNG avatars from initials, for example for printer user profiles. Runs locally on
Linux and Windows with its own font, so the same initials always give the same image.

## Installation

Download the archive for your system and `SHA256SUMS` from
[GitHub Releases](https://github.com/ajsem1337/avatary-canon/releases).

Linux:

```sh
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf avatary-canon-*-x86_64-linux.tar.gz
```

Windows (PowerShell):

```powershell
Get-FileHash .\avatary-canon-*-x86_64-windows.zip   # compare with SHA256SUMS
Expand-Archive .\avatary-canon-*-x86_64-windows.zip -DestinationPath .
```

## Usage

```sh
avatary-canon --user mc                              # avatary/etg_MC.png
avatary-canon --user "łż" --outdir "gotowe awatary"
```

| Argument | Purpose |
| --- | --- |
| `--user` | Required. The first two letters or digits become the initials. |
| `--outdir` | Output directory, `avatary` by default. Created automatically. |
| `--font-license` | Shows the license of the embedded font. |

**An existing file with the same name is overwritten without asking.**
Colors, characters and exit codes: [reference](https://github.com/ajsem1337/avatary-canon/blob/main/docs/reference.md).

## Development

```sh
cargo test
cargo build --release   # target/release/avatary-canon
```

Pushing a `vX.Y.Z` tag that matches `Cargo.toml` builds a draft release. Changes: [CHANGELOG.md](CHANGELOG.md).
The Python version stays unmaintained on the
[`legacy-python`](https://github.com/ajsem1337/avatary-canon/tree/legacy-python) branch.

## License

MIT: [LICENSE](LICENSE). The embedded DejaVu Sans Bold font keeps
[its own license](fonts/LICENSE-DejaVu).

---

<p align="center"><sub>Built by <a href="https://github.com/ajsem1337">ajsem</a> with AI assistance.</sub></p>
