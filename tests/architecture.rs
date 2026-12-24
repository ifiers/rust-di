//! 구조 검사: 이 crate의 층 표시와 의존을 본다.
//!
//! 1. 의존이 하나도 없다. 정상·빌드·시험 의존, 모든 기능과 모든 플랫폼을 본다.
//! 2. `Cargo.toml`의 `[package.metadata.architecture]` 표시가 [`MARKS`]와 같다.
//!
//! JSON 파서도 의존이라서 `cargo metadata` 대신 `cargo tree`의 줄과 `Cargo.toml`의 글을 읽는다.

use std::process::Command;

const MARKS: [&str; 2] = ["layer = \"application\"", "kernel = true"];

#[test]
fn di_depends_on_nothing() {
    let output = Command::new(env!("CARGO"))
        .args(["tree", "--locked", "--all-features", "--target", "all"])
        .args(["-e", "normal,build,dev", "--prefix", "none"])
        .args([
            "--manifest-path",
            concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
        ])
        .output()
        .expect("run cargo tree");
    assert!(
        output.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = String::from_utf8_lossy(&output.stdout);
    let crates: Vec<&str> = tree
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('['))
        .collect();
    assert!(
        matches!(crates[..], [only] if only.starts_with("di v")),
        "di must not depend on any crate:\n{tree}"
    );
}

#[test]
fn di_is_marked_as_an_application_kernel() {
    let marks: Vec<&str> = include_str!("../Cargo.toml")
        .lines()
        .skip_while(|line| *line != "[package.metadata.architecture]")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .collect();
    assert_eq!(marks, MARKS);
}
