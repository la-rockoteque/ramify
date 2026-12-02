//! `ramify step asked --json`: what the approvals window gets for each file of a request.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ramify-approvals-images-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

fn git(args: &[&str], dir: &Path) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

fn ramify(fixture: &Path, args: &[&str]) -> String {
    run(Path::new(env!("CARGO_BIN_EXE_ramify")), fixture, args)
}

/// The reference implementation the CLI must match, in tests/reference.
fn reference(fixture: &Path, args: &[&str]) -> String {
    let binary = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reference/bin/ramify");
    run(&binary, fixture, args)
}

fn run(binary: &Path, fixture: &Path, args: &[&str]) -> String {
    let output = Command::new(binary)
        .args(args)
        .env("RAMIFY_ROOT", fixture)
        .env("RAMIFY_STATE_DIR", fixture.join("state"))
        .env("RAMIFY_REGISTRY", fixture.join("registry"))
        // The repo's own workflows. RAMIFY_POPUP=0 keeps the approvals window shut.
        .env("RAMIFY_HOME", Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())
        .env("RAMIFY_POPUP", "0")
        .env_remove("RAMIFY_SHELL")
        .output()
        .expect("ramify runs");
    assert!(output.status.success(), "ramify {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The first bytes of a PNG: the signature, then a header chunk. They are not UTF-8.
const PNG: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, b'I', b'H', b'D', b'R', 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0xff, 0xfe,
];

#[test]
fn an_attached_image_reaches_the_approvals_window_as_an_image() {
    let fixture = temp("png");
    git(&["init", "-q", "-b", "main"], &fixture);
    fs::write(fixture.join(".ramify.conf"), "RAMIFY_SERVICES=\"\"\n").unwrap();
    let folder = fixture.join(".ramify/work/demo");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("order.md"),
        "---\nworkflow: feature\nlane: standard\nbranch: main\ntags: []\ncreated: 2026-11-01\nsteps: []\n---\n\n# demo\n",
    )
    .unwrap();
    fs::write(folder.join("spec.md"), "The spec.\n").unwrap();
    fs::write(folder.join("shot.png"), PNG).unwrap();
    git(&["add", "."], &fixture);
    git(&["commit", "-qm", "init"], &fixture);

    ramify(
        &fixture,
        &["step", "ask", "spec", "--file", ".ramify/work/demo/spec.md", "--file", ".ramify/work/demo/shot.png"],
    );
    let asked: serde_json::Value = serde_json::from_str(&ramify(&fixture, &["step", "asked", "--json"])).unwrap();
    let files = asked["files"].as_array().unwrap();
    let file = |path: &str| files.iter().find(|f| f["path"] == path).unwrap_or_else(|| panic!("{path} in {files:?}"));

    let shot = file(".ramify/work/demo/shot.png");
    assert_eq!(shot.get("text"), None, "the image came as text: {shot}");
    assert_eq!(
        shot["image"],
        "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJ//4="
    );
    // A text file still comes as text.
    assert_eq!(file(".ramify/work/demo/spec.md")["text"], "The spec.\n");
    // The reference gives the same files.
    let shell: serde_json::Value = serde_json::from_str(&reference(&fixture, &["step", "asked", "--json"])).unwrap();
    assert_eq!(shell["files"], asked["files"]);
}
