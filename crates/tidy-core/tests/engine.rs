// SPDX-License-Identifier: Apache-2.0
use std::path::Path;

#[test]
fn measure_counts() {
    let m = tidy_core::measure_text(b"hello world\nsecond line\n");
    assert_eq!(m.words, 4);
    assert_eq!(m.lines, 2);
    assert_eq!(m.bytes, 24);
}

#[test]
fn classify_text_and_binary() {
    assert_eq!(tidy_core::classify_bytes(b"plain"), "text");
    assert_eq!(tidy_core::classify_bytes(&[0, 1, 2]), "binary");
    assert_eq!(tidy_core::classify_bytes(b""), "empty");
}

#[test]
fn check_json_types() {
    let p = Path::new("x.json");
    assert_eq!(tidy_core::check_json("{}", p).unwrap(), "object");
    assert_eq!(tidy_core::check_json("[1]", p).unwrap(), "array");
    assert!(tidy_core::check_json("{", p).is_err());
}

#[test]
fn check_toml_valid() {
    let p = Path::new("x.toml");
    assert_eq!(tidy_core::check_toml("a = 1", p).unwrap(), "table");
    assert!(tidy_core::check_toml("a = ", p).is_err());
}

#[test]
fn missing_path_is_typed() {
    let e = match tidy_core::inspect_file(Path::new("definitely-missing-xyz")) {
        Err(e) => e,
        Ok(_) => panic!("expected not_found"),
    };
    assert_eq!(e.code(), "tidy-core/not_found");
    assert_eq!(e.group(), "fix_the_input");
}

#[test]
fn seal_is_deterministic_and_sensitive() {
    let dir = std::env::temp_dir().join("tidy-core-seal-test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"alpha").unwrap();
    let s1 = tidy_core::seal_corpus(&dir).unwrap();
    let s2 = tidy_core::seal_corpus(&dir).unwrap();
    assert_eq!(s1.digest, s2.digest);
    std::fs::write(dir.join("a.txt"), b"changed").unwrap();
    let s3 = tidy_core::seal_corpus(&dir).unwrap();
    assert_ne!(s1.digest, s3.digest);
    let _ = std::fs::remove_dir_all(&dir);
}
