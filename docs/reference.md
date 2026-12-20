# Reference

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
license is in [`fonts/LICENSE-DejaVu`](../fonts/LICENSE-DejaVu), in the release
archives and behind `--font-license`.
The font keeps its own license; the rest of the project is MIT-licensed
([`LICENSE`](../LICENSE)).

## Errors

Exit code `0` means success; `2` means invalid arguments or no letters/digits in
`--user`; `1` means the directory or file could not be written. Check the error
message, directory path and write permissions.
