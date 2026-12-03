//! Files made by released versions must keep opening. The fixtures in `tests/fixtures/v0.1.0` are
//! frozen; if a test here fails, the change broke files that users already have.

use std::path::{Path, PathBuf};
use std::process::Command;

const PASS: &str = "fixture passphrase";
const OTHER: &str = "second fixture passphrase";

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("v0.1.0")
}

/// Runs the command line tool in the fixture folder and returns the file it wrote.
fn recover(name: &str, args: &[&str]) -> Vec<u8> {
    let out = std::env::temp_dir().join(format!("stegosaur-compat-{name}-{}", std::process::id()));
    let _ = std::fs::remove_file(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_stegosaur"))
        .current_dir(fixtures())
        .args(args)
        .arg("--out")
        .arg(&out)
        .env_remove("STEGOSAUR_PASS")
        .output()
        .unwrap();
    assert!(run.status.success(), "{name}: {}", String::from_utf8_lossy(&run.stderr));
    let bytes = std::fs::read(&out).unwrap();
    let _ = std::fs::remove_file(out);
    bytes
}

fn expected(name: &str) -> Vec<u8> {
    std::fs::read(fixtures().join(name)).unwrap()
}

#[test]
fn every_cover_format_still_opens() {
    for ext in ["png", "bmp", "tiff", "ppm", "webp", "jpg", "wav", "flac"] {
        let file = format!("single.{ext}");
        assert_eq!(recover(&file, &["extract", &file, "--pass", PASS]), expected("secret.txt"), "{ext}");
    }
}

#[test]
fn replace_mode_and_no_parity_still_open() {
    assert_eq!(recover("replace", &["extract", "replace.png", "--pass", PASS]), expected("secret.txt"));
    assert_eq!(recover("noparity", &["extract", "noparity.png", "--pass", PASS, "--parity", "0"]), expected("secret.txt"));
}

#[test]
fn both_files_of_a_hidden_layout_still_open() {
    assert_eq!(recover("public", &["hidden-extract", "hidden.png", "--pass", PASS]), expected("public.txt"));
    assert_eq!(recover("hidden", &["hidden-extract", "hidden.png", "--pass", OTHER]), expected("secret.txt"));
}

#[test]
fn the_extra_room_block_still_opens() {
    assert_eq!(recover("extraroom", &["extract", "extraroom.png", "--pass", PASS]), expected("big.bin"));
}

#[test]
fn any_two_of_three_shares_still_rebuild_the_secret() {
    let pairs = [["shares/cover.png", "shares/cover.bmp"], ["shares/cover.png", "shares/cover.wav"], ["shares/cover.bmp", "shares/cover.wav"]];
    for (i, [a, b]) in pairs.into_iter().enumerate() {
        assert_eq!(recover(&format!("join{i}"), &["join", a, b, "--pass", PASS]), expected("secret.txt"), "{a} {b}");
    }
}

#[test]
fn cover_text_of_every_style_still_opens() {
    for style in ["prose", "syslog", "postgres", "nginx", "env"] {
        let file = format!("text-{style}.txt");
        assert_eq!(recover(&file, &["text-extract", &file, "--pass", PASS, "--style", style]), expected("secret.txt"), "{style}");
    }
}
