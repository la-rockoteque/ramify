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

#[test]
fn images_past_the_budget_of_a_request_come_as_a_line_of_text() {
    let fixture = temp("budget");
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
    // 3 MB, then 2 MB: the second goes past the 4 MB budget. The small SVG after them still fits.
    fs::write(folder.join("big.png"), vec![0x89; 3 << 20]).unwrap();
    fs::write(folder.join("SECOND.PNG"), vec![0x89; 2 << 20]).unwrap();
    fs::write(folder.join("plan.svg"), "<svg xmlns='http://www.w3.org/2000/svg'/>").unwrap();
    git(&["add", "."], &fixture);
    git(&["commit", "-qm", "init"], &fixture);

    let names: Vec<String> =
        ["spec.md", "big.png", "SECOND.PNG", "plan.svg"].iter().map(|name| format!(".ramify/work/demo/{name}")).collect();
    let mut args = vec!["step", "ask", "spec"];
    for name in &names {
        args.extend(["--file", name.as_str()]);
    }
    ramify(&fixture, &args);
    let asked: serde_json::Value = serde_json::from_str(&ramify(&fixture, &["step", "asked", "--json"])).unwrap();
    let files = asked["files"].as_array().unwrap();
    let file = |path: &str| files.iter().find(|f| f["path"] == path).unwrap_or_else(|| panic!("{path} in {files:?}"));

    assert!(file(".ramify/work/demo/big.png")["image"].as_str().unwrap().starts_with("data:image/png;base64,iYmJ"));
    assert_eq!(
        file(".ramify/work/demo/SECOND.PNG")["text"],
        "(.ramify/work/demo/SECOND.PNG is 2.0 MB, past the 4 MB of images the window shows for one request: open it from the worktree)"
    );
    assert_eq!(
        file(".ramify/work/demo/plan.svg")["image"],
        "data:image/svg+xml;base64,PHN2ZyB4bWxucz0naHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmcnLz4="
    );
    let shell: serde_json::Value = serde_json::from_str(&reference(&fixture, &["step", "asked", "--json"])).unwrap();
    assert_eq!(shell["files"], asked["files"]);
}
