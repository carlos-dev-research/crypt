//! Runs the compiled program the way a user would.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A folder of its own for each test, emptied when the test starts.
fn workspace(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn crypt(dir: &Path, password: &str, args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_crypt"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("crypt should start");
    // The program may exit without reading the password, so a write error is fine.
    let _ = writeln!(child.stdin.take().unwrap(), "{password}");
    child.wait_with_output().unwrap()
}

fn succeeds(dir: &Path, password: &str, args: &[&str]) -> String {
    let out = crypt(dir, password, args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn fails(dir: &Path, password: &str, args: &[&str], reason: &str) {
    let out = crypt(dir, password, args);
    let message = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(message.contains(reason), "{message}");
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn fixture(name: &str, dir: &Path) {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    fs::copy(from.join(name), dir.join(name)).unwrap();
}

#[test]
fn help_and_version() {
    let dir = workspace("help");
    for args in [&[][..], &["--help"], &["encrypt", "--help"]] {
        assert!(succeeds(&dir, "", args).contains("Usage: crypt"));
    }
    let version = format!("crypt {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(succeeds(&dir, "", &["--version"]), version);
}

#[test]
fn bad_commands_are_explained() {
    let dir = workspace("bad");
    fs::write(dir.join("plain.txt"), "x").unwrap();
    fails(&dir, "p", &["nope"], "unknown command 'nope'");
    fails(&dir, "p", &["encrypt"], "exactly one path");
    fails(&dir, "p", &["encrypt", "a", "b"], "exactly one path");
    fails(
        &dir,
        "p",
        &["encrypt", "--wat", "a"],
        "unknown option '--wat'",
    );
    fails(&dir, "p", &["encrypt", "missing"], "missing");
    fails(&dir, "p", &["decrypt", "plain.txt"], "ending in .encrypted");
    fails(&dir, "", &["encrypt", "plain.txt"], "password is empty");
}

#[test]
fn file_round_trip_keeps_the_original() {
    let dir = workspace("file");
    let data = [0, 255, 13, 10, 65];
    fs::write(dir.join("a.bin"), data).unwrap();
    succeeds(&dir, "pä ss", &["encrypt", "a.bin"]);
    assert_eq!(names(&dir), ["a.bin", "a.bin.encrypted"]);
    fs::remove_file(dir.join("a.bin")).unwrap();
    succeeds(&dir, "pä ss", &["decrypt", "a.bin.encrypted"]);
    assert_eq!(fs::read(dir.join("a.bin")).unwrap(), data);
}

#[test]
fn folder_round_trip() {
    let dir = workspace("folder");
    fs::create_dir_all(dir.join("my.docs/sub/empty")).unwrap();
    fs::write(dir.join("my.docs/top.txt"), "top").unwrap();
    fs::write(dir.join("my.docs/sub/año.txt"), "deep").unwrap();
    succeeds(&dir, "p", &["encrypt", "my.docs/"]);
    assert_eq!(names(&dir), ["my.docs", "my.docs.zip.encrypted"]);
    fs::remove_dir_all(dir.join("my.docs")).unwrap();
    succeeds(&dir, "p", &["decrypt", "my.docs.zip.encrypted"]);
    assert_eq!(names(&dir), ["my.docs", "my.docs.zip.encrypted"]);
    assert_eq!(names(&dir.join("my.docs")), ["sub", "top.txt"]);
    assert_eq!(fs::read(dir.join("my.docs/sub/año.txt")).unwrap(), b"deep");
    assert!(dir.join("my.docs/sub/empty").is_dir());
}

#[test]
fn wrong_password_creates_nothing() {
    let dir = workspace("wrong");
    fixture("note.txt.encrypted", &dir);
    fails(
        &dir,
        "nope",
        &["decrypt", "note.txt.encrypted"],
        "wrong password",
    );
    assert_eq!(names(&dir), ["note.txt.encrypted"]);
}

#[test]
fn existing_files_are_replaced_only_with_force() {
    let dir = workspace("force");
    fixture("note.txt.encrypted", &dir);
    fs::write(dir.join("note.txt"), "mine").unwrap();
    for command in [["encrypt", "note.txt"], ["decrypt", "note.txt.encrypted"]] {
        fails(&dir, "correct horse", &command, "already exists");
    }
    assert_eq!(fs::read(dir.join("note.txt")).unwrap(), b"mine");
    succeeds(
        &dir,
        "correct horse",
        &["decrypt", "--force", "note.txt.encrypted"],
    );
    assert_eq!(
        fs::read(dir.join("note.txt")).unwrap(),
        b"hello from pycrypt\n"
    );
}

/// The fixtures were made by the original pycrypt.py. They must always open.
#[test]
fn opens_files_made_by_pycrypt() {
    let dir = workspace("pycrypt");
    fixture("note.txt.encrypted", &dir);
    fixture("photos.zip.encrypted", &dir);
    succeeds(&dir, "correct horse", &["decrypt", "note.txt.encrypted"]);
    assert_eq!(
        fs::read(dir.join("note.txt")).unwrap(),
        b"hello from pycrypt\n"
    );
    succeeds(&dir, "correct horse", &["decrypt", "photos.zip.encrypted"]);
    assert_eq!(fs::read(dir.join("photos/a.txt")).unwrap(), b"top\n");
    assert_eq!(fs::read(dir.join("photos/sub/b.bin")).unwrap(), [0, 1, 255]);
    assert_eq!(fs::read(dir.join("photos/sub/año.txt")).unwrap(), b"x");
    assert!(dir.join("photos/sub/empty").is_dir());
}

#[cfg(unix)]
#[test]
fn folder_keeps_permissions_and_reports_skipped_links() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let dir = workspace("unix");
    fs::create_dir_all(dir.join("d/real")).unwrap();
    fs::write(dir.join("d/run.sh"), "x").unwrap();
    fs::set_permissions(dir.join("d/run.sh"), fs::Permissions::from_mode(0o750)).unwrap();
    symlink("run.sh", dir.join("d/file-link")).unwrap();
    symlink("..", dir.join("d/folder-link")).unwrap();
    let output = succeeds(&dir, "p", &["encrypt", "d"]);
    assert!(output.contains("Skipped folder-link"), "{output}");
    fs::remove_dir_all(dir.join("d")).unwrap();
    succeeds(&dir, "p", &["decrypt", "d.zip.encrypted"]);
    assert_eq!(names(&dir.join("d")), ["file-link", "real", "run.sh"]);
    let mode = fs::metadata(dir.join("d/run.sh"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o750);
}
