//! The avatary-canon command in a temporary directory.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A fresh working directory, removed afterwards.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cli-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Dir(path)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_avatary-canon")).args(args).current_dir(&self.0).output().unwrap()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// A 256 × 256 8-bit RGB PNG.
fn assert_avatar(path: &Path) {
    let file = fs::read(path).unwrap();
    assert_eq!(&file[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(&file[12..16], b"IHDR");
    assert_eq!(&file[16..29], [0, 0, 1, 0, 0, 0, 1, 0, 8, 2, 0, 0, 0]);
    assert!(file.ends_with(b"IEND\xae\x42\x60\x82"));
}

#[test]
fn default_output_is_a_png_in_avatary() {
    let dir = Dir::new();
    let result = dir.run(&["--user", "mc"]);
    assert_eq!(result.status.code(), Some(0), "{}", stderr(&result));
    assert_eq!(stderr(&result), "");
    let shown = PathBuf::from(stdout(&result).trim_end());
    assert_eq!(shown, Path::new("avatary").join("etg_MC.png"));
    assert_avatar(&dir.0.join(shown));
}

#[test]
fn custom_output_directory_is_created_and_files_are_overwritten() {
    let dir = Dir::new();
    let output = dir.0.join("nested folder").join("avatars").join("etg_MC.png");
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    fs::write(&output, "old file").unwrap();
    let outdir = output.parent().unwrap().to_str().unwrap();
    let result = dir.run(&["--user", " m-c ", "--outdir", outdir]);
    assert_eq!(result.status.code(), Some(0), "{}", stderr(&result));
    assert_eq!(PathBuf::from(stdout(&result).trim_end()), output);
    assert_avatar(&output);
    let fresh = dir.0.join("new").join("dir");
    let result = dir.run(&[&format!("--outdir={}", fresh.display()), "--user=mc"]);
    assert_eq!(result.status.code(), Some(0), "{}", stderr(&result));
    assert_avatar(&fresh.join("etg_MC.png"));
}

#[test]
fn polish_initials_are_kept_in_the_file_name() {
    let dir = Dir::new();
    let result = dir.run(&["--user", "łż"]);
    assert_eq!(result.status.code(), Some(0), "{}", stderr(&result));
    let shown = PathBuf::from(stdout(&result).trim_end());
    assert_eq!(shown.file_name().unwrap(), "etg_ŁŻ.png");
    assert_avatar(&dir.0.join(shown));
}

#[test]
fn usage_errors_exit_2_without_output() {
    let dir = Dir::new();
    for args in [&["--user="][..], &["--user", " "], &["--user=---"], &[], &["--user"], &["--bogus", "--user", "mc"], &["extra", "--user", "mc"]] {
        let result = dir.run(args);
        assert_eq!(result.status.code(), Some(2), "{args:?}");
        assert_eq!(stdout(&result), "", "{args:?}");
        assert!(stderr(&result).starts_with("usage: avatary-canon"), "{args:?}");
    }
    assert!(stderr(&dir.run(&["--user=---"])).contains("Podaj 1-2 znaki"));
    assert!(!dir.0.join("avatary").exists());
}

#[test]
fn write_errors_exit_1_and_leave_files_alone() {
    let dir = Dir::new();
    let file = dir.0.join("file");
    fs::write(&file, "existing file").unwrap();
    let result = dir.run(&["--user", "mc", "--outdir", file.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(stdout(&result), "");
    assert!(stderr(&result).starts_with("Nie udało się utworzyć awatara: "), "{}", stderr(&result));
    assert_eq!(fs::read_to_string(&file).unwrap(), "existing file");

    let taken = dir.0.join("avatary").join("etg_MC.png");
    fs::create_dir_all(&taken).unwrap();
    let result = dir.run(&["--user", "mc"]);
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(stdout(&result), "");
    assert!(taken.is_dir());
}

#[test]
fn help_and_font_license() {
    let dir = Dir::new();
    let help = dir.run(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(stdout(&help).starts_with("usage: avatary-canon"));
    let license = dir.run(&["--font-license"]);
    assert_eq!(license.status.code(), Some(0));
    assert!(stdout(&license).starts_with("Fonts are (c) Bitstream"));
}
