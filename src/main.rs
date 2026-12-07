//! avatary-canon: a 256 × 256 PNG avatar with one or two initials.
//!
//! The font (DejaVu Sans Bold 2.37) is part of the program, so an avatar looks
//! the same on every computer.

use ab_glyph::{Font, FontRef, Glyph, PxScale, ScaleFont, point};
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use unicode_normalization::UnicodeNormalization;

const SIZE: u32 = 256;
const FONT: &[u8] = include_bytes!("../fonts/DejaVuSans-Bold.ttf");
const FONT_LICENSE: &str = include_str!("../fonts/LICENSE-DejaVu");
const USAGE: &str = "usage: avatary-canon [-h] [--font-license] --user USER [--outdir OUTDIR]";
const HELP: &str = "\
Generate an avatar with initials.

options:
  -h, --help       show this help message and exit
  --user USER      Initials, e.g. mc
  --outdir OUTDIR  Output directory (default: avatary)
  --font-license   show the license of the embedded DejaVu Sans Bold font and exit";

/// Letters and digits as Python's `str.isalnum()` counts them, which the
/// previous version used: no combining marks and no circled or squared letters.
fn is_alnum(c: char) -> bool {
    c.is_alphanumeric()
        && !unicode_normalization::char::is_combining_mark(c)
        && !matches!(c, '\u{24B6}'..='\u{24E9}' | '\u{1F130}'..='\u{1F149}' | '\u{1F150}'..='\u{1F169}' | '\u{1F170}'..='\u{1F189}')
}

/// Uppercase, NFC, letters and digits only, the first two characters.
fn normalize_initials(text: &str) -> String {
    text.trim().to_uppercase().nfc().filter(|&c| is_alnum(c)).take(2).collect()
}

/// SHA-256; only the background colour depends on it.
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let t1 = hh.wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25))
                .wrapping_add((e & f) ^ (!e & g)).wrapping_add(K[i]).wrapping_add(w[i]);
            let t2 = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22)).wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (hh, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        }
        for (state, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *state = state.wrapping_add(value);
        }
    }
    let mut digest = [0; 32];
    for (bytes, word) in digest.chunks_mut(4).zip(h) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    digest
}

type Rgb = [u8; 3];

/// The same initials always get the same background.
fn bg_from_text(text: &str) -> Rgb {
    let h = sha256(text.as_bytes());
    [h[0] % 201, h[1] % 201, h[2] % 201]
}

/// Relative sRGB luminance, with gamma correction.
fn luminance(rgb: Rgb) -> f64 {
    let [r, g, b] = rgb.map(|value| {
        let value = f64::from(value) / 255.0;
        if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Black or white, whichever has the higher WCAG contrast with the background.
fn fg_for_bg(bg: Rgb) -> Rgb {
    let light = luminance(bg);
    if (light + 0.05) / 0.05 >= 1.05 / (light + 0.05) { [0, 0, 0] } else { [255, 255, 255] }
}

fn font() -> FontRef<'static> {
    FontRef::try_from_slice(FONT).expect("the embedded font is valid")
}

/// Glyphs on a baseline at y = 0, `size` pixels per em, with kerning.
fn layout(font: &FontRef, text: &str, size: f32) -> Vec<Glyph> {
    let units_per_em = font.units_per_em().expect("the embedded font has units per em");
    let scale = PxScale::from(size * font.height_unscaled() / units_per_em);
    let scaled = font.as_scaled(scale);
    let mut glyphs: Vec<Glyph> = Vec::new();
    let mut x = 0.0;
    for c in text.chars() {
        let id = font.glyph_id(c);
        if let Some(previous) = glyphs.last() {
            x += scaled.kern(previous.id, id);
        }
        glyphs.push(id.with_scale_and_position(scale, point(x, 0.0)));
        x += scaled.h_advance(id);
    }
    glyphs
}

/// The bounds of the ink, `[left, top, right, bottom]` in pixels.
fn ink_bounds(font: &FontRef, glyphs: &[Glyph]) -> Option<[f32; 4]> {
    glyphs.iter().filter_map(|glyph| {
        let outline = font.outline(glyph.id)?;
        let scaled = font.as_scaled(glyph.scale);
        let (h, v) = (scaled.h_scale_factor(), scaled.v_scale_factor());
        let (b, p) = (outline.bounds, glyph.position);
        // Font units point up, pixels down; take the top and bottom whichever way round they come.
        let (top, bottom) = (b.min.y.max(b.max.y), b.min.y.min(b.max.y));
        Some([p.x + b.min.x * h, p.y - top * v, p.x + b.max.x * h, p.y - bottom * v])
    }).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
}

/// RGB pixels, row by row: the initials centred on their background, as large
/// as 100/256 of the canvas allows within 85 % of its width and height.
fn create_avatar(initials: &str, width: u32, height: u32) -> Vec<u8> {
    let font = font();
    let (bg, fg) = (bg_from_text(initials), fg_for_bg(bg_from_text(initials)));
    let mut size = (width.min(height) * 100 / 256).max(1);
    let (glyphs, bounds) = loop {
        let glyphs = layout(&font, initials, size as f32);
        let bounds = ink_bounds(&font, &glyphs);
        let fits = bounds.is_none_or(|[l, t, r, b]| r - l <= width as f32 * 0.85 && b - t <= height as f32 * 0.85);
        if size == 1 || fits {
            break (glyphs, bounds);
        }
        size -= 1;
    };
    // Coverage of the whole text; overlapping glyphs keep the higher value.
    let mut mask = vec![0f32; (width * height) as usize];
    if let Some([left, top, right, bottom]) = bounds {
        let dx = width as f32 / 2.0 - (left + right) / 2.0;
        let dy = height as f32 / 2.0 - (top + bottom) / 2.0;
        for mut glyph in glyphs {
            glyph.position = point(glyph.position.x + dx, glyph.position.y + dy);
            let Some(outlined) = font.outline_glyph(glyph) else { continue };
            let origin = outlined.px_bounds().min;
            outlined.draw(|x, y, coverage| {
                let (x, y) = (origin.x as i64 + i64::from(x), origin.y as i64 + i64::from(y));
                if (0..i64::from(width)).contains(&x) && (0..i64::from(height)).contains(&y) {
                    let cell = &mut mask[(y * i64::from(width) + x) as usize];
                    *cell = cell.max(coverage.min(1.0));
                }
            });
        }
    }
    mask.iter().flat_map(|&coverage| {
        let alpha = (coverage * 255.0).round() as u32;
        [0, 1, 2].map(|i| ((u32::from(bg[i]) * (255 - alpha) + u32::from(fg[i]) * alpha + 127) / 255) as u8)
    }).collect()
}

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), |crc, _| (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg()))
    })
}

/// An 8-bit RGB PNG without transparency.
fn png(width: u32, height: u32, rgb: &[u8]) -> Vec<u8> {
    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let crc = crc32(&out[start..]);
        out.extend_from_slice(&crc.to_be_bytes());
    }
    let mut rows = Vec::with_capacity(rgb.len() + height as usize);
    for row in rgb.chunks(width as usize * 3) {
        rows.push(0); // no filter
        rows.extend_from_slice(row);
    }
    let mut header = [0; 13];
    header[..4].copy_from_slice(&width.to_be_bytes());
    header[4..8].copy_from_slice(&height.to_be_bytes());
    header[8..10].copy_from_slice(&[8, 2]); // 8 bits per channel, RGB
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut out, b"IHDR", &header);
    chunk(&mut out, b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&rows, 10));
    chunk(&mut out, b"IEND", &[]);
    out
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("{USAGE}\navatary-canon: error: {message}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut user = None;
    let mut outdir = OsString::from("avatary");
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let text = arg.to_string_lossy().into_owned();
        let (name, inline) = match text.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name.to_owned(), Some(value.to_owned())),
            _ => (text.clone(), None),
        };
        match name.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}\n\n{HELP}");
                return ExitCode::SUCCESS;
            }
            "--font-license" => {
                print!("{FONT_LICENSE}");
                return ExitCode::SUCCESS;
            }
            "--user" | "--outdir" => {
                let value = match inline {
                    Some(value) => OsString::from(value),
                    None => match args.next() {
                        Some(value) => value,
                        None => return usage_error(&format!("argument {name}: expected one argument")),
                    },
                };
                if name == "--user" { user = Some(value) } else { outdir = value }
            }
            _ => return usage_error(&format!("unrecognized arguments: {text}")),
        }
    }
    let Some(user) = user else { return usage_error("the following arguments are required: --user") };
    let initials = normalize_initials(&user.to_string_lossy());
    if initials.is_empty() {
        return usage_error("Podaj 1-2 znaki (litery/cyfry), np. --user mc");
    }
    let outdir = PathBuf::from(outdir);
    let out_path = outdir.join(format!("etg_{initials}.png"));
    let image = png(SIZE, SIZE, &create_avatar(&initials, SIZE, SIZE));
    if let Err(error) = fs::create_dir_all(&outdir).and_then(|()| fs::write(&out_path, image)) {
        eprintln!("Nie udało się utworzyć awatara: {error}");
        return ExitCode::from(1);
    }
    println!("{}", out_path.display());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_are_cleaned_and_truncated() {
        for (value, expected) in [
            (" mc ", "MC"), ("a-b_3", "AB"), ("łż", "ŁŻ"), ("7", "7"), (" -- ", ""), ("Jan Kowalski", "JA"),
            ("ß", "SS"), ("\u{24B6}b", "B"), ("ąęśćńóźż", "ĄĘ"),
        ] {
            assert_eq!(normalize_initials(value), expected, "{value}");
        }
    }

    #[test]
    fn equivalent_unicode_has_the_same_initials() {
        assert_eq!(normalize_initials("z\u{307}c\u{301}"), normalize_initials("żć"));
        assert_eq!(normalize_initials("z\u{307}c\u{301}"), "ŻĆ");
    }

    #[test]
    fn sha256_matches_the_standard() {
        let hex = |digest: [u8; 32]| digest.iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(hex(sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(hex(sha256(long)), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    }

    #[test]
    fn background_remains_compatible() {
        assert_eq!(bg_from_text("MC"), [1, 52, 171]);
    }

    #[test]
    fn foreground_chooses_the_more_readable_colour() {
        for (background, expected) in [
            ([0, 0, 0], [255, 255, 255]), ([255, 255, 255], [0, 0, 0]), ([0, 160, 0], [0, 0, 0]),
            ([200, 0, 0], [255, 255, 255]), ([120, 120, 120], [0, 0, 0]),
        ] {
            assert_eq!(fg_for_bg(background), expected, "{background:?}");
        }
    }

    #[test]
    fn the_font_has_polish_letters_and_digits() {
        let font = font();
        for c in "AĄBCĆDEĘFGHIJKLŁMNŃOÓPQRSŚTUVWXYZŹŻ0123456789".chars() {
            assert_ne!(font.glyph_id(c).0, 0, "{c}");
        }
    }

    /// `[left, top, right, bottom]` of the pixels that are not background, inclusive.
    fn text_bounds(rgb: &[u8], width: u32, initials: &str) -> [u32; 4] {
        let bg = bg_from_text(initials);
        let mut bounds = [u32::MAX, u32::MAX, 0, 0];
        for (i, pixel) in rgb.chunks(3).enumerate() {
            if pixel != bg {
                let (x, y) = (i as u32 % width, i as u32 / width);
                bounds = [bounds[0].min(x), bounds[1].min(y), bounds[2].max(x), bounds[3].max(y)];
            }
        }
        bounds
    }

    #[test]
    fn rendering_is_repeatable_and_centred() {
        for initials in ["MC", "WW", "IJ", "ŁŻ", "7", "ĄĘ"] {
            let image = create_avatar(initials, SIZE, SIZE);
            assert_eq!(image.len(), (SIZE * SIZE * 3) as usize);
            assert_eq!(image, create_avatar(initials, SIZE, SIZE));
            let [left, top, right, bottom] = text_bounds(&image, SIZE, initials);
            let centre = |a: u32, b: u32| (a + b + 1) as f32 / 2.0;
            assert!((centre(left, right) - 128.0).abs() <= 1.0, "{initials}: {left}..{right}");
            assert!((centre(top, bottom) - 128.0).abs() <= 1.0, "{initials}: {top}..{bottom}");
            assert!(right - left > 20 && bottom - top > 50, "{initials}: text too small");
            // Only the two colours and antialiased edges between them.
            assert!(image.chunks(3).any(|pixel| pixel == fg_for_bg(bg_from_text(initials))));
        }
    }

    #[test]
    fn text_fits_smaller_canvases() {
        for (width, height) in [(64, 64), (128, 64)] {
            let image = create_avatar("WW", width, height);
            let [left, top, right, bottom] = text_bounds(&image, width, "WW");
            assert!(left > 0 && top > 0 && right < width - 1 && bottom < height - 1, "{width}x{height}");
        }
    }

    #[test]
    fn png_is_valid_and_holds_the_pixels() {
        let rgb = create_avatar("MC", SIZE, SIZE);
        let file = png(SIZE, SIZE, &rgb);
        assert_eq!(&file[..8], b"\x89PNG\r\n\x1a\n");
        let mut chunks = Vec::new();
        let mut rest = &file[8..];
        while !rest.is_empty() {
            let length = u32::from_be_bytes(rest[..4].try_into().unwrap()) as usize;
            let (kind, data) = (&rest[4..8], &rest[8..8 + length]);
            let crc = u32::from_be_bytes(rest[8 + length..12 + length].try_into().unwrap());
            assert_eq!(crc, crc32(&rest[4..8 + length]));
            chunks.push((kind.to_vec(), data.to_vec()));
            rest = &rest[12 + length..];
        }
        let kinds: Vec<&[u8]> = chunks.iter().map(|(kind, _)| kind.as_slice()).collect();
        assert_eq!(kinds, [&b"IHDR"[..], b"IDAT", b"IEND"]);
        assert_eq!(chunks[0].1, [0, 0, 1, 0, 0, 0, 1, 0, 8, 2, 0, 0, 0]);
        let rows = miniz_oxide::inflate::decompress_to_vec_zlib(&chunks[1].1).unwrap();
        let pixels: Vec<u8> = rows.chunks(SIZE as usize * 3 + 1).flat_map(|row| {
            assert_eq!(row[0], 0);
            row[1..].to_vec()
        }).collect();
        assert_eq!(pixels, rgb);
    }
}
