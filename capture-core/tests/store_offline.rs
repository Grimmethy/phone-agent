use std::fs;
use std::path::{Path, PathBuf};

use capture_core::{CaptureRecord, Store};

/// Fresh scratch folder under the system temp dir, unique per test name.
fn scratch(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("capture-core-{}-{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).expect("create scratch folder");
    p
}

fn cleanup(p: &Path) {
    let _ = fs::remove_dir_all(p);
}

fn sample(id: &str) -> CaptureRecord {
    CaptureRecord {
        id: id.to_string(),
        time_ms: 1_767_000_000_000,
        app: "example-app".to_string(),
        link: Some("https://example.invalid/page".to_string()),
        voice_path: Some("voice/clip-1.m4a".to_string()),
        typed_text: Some("typed words".to_string()),
        screenshot_path: Some("shots/shot-1.png".to_string()),
        tags: vec!["one".to_string(), "two".to_string()],
    }
}

#[test]
fn capture_persists_offline() {
    let root = scratch("capture_persists_offline");
    let store = Store::new(&root);
    let rec = sample("cap-0001");

    store.persist(&rec).expect("persist");

    assert!(root.join("pending").join("cap-0001.json").exists());
    let names: Vec<String> = fs::read_dir(root.join("pending"))
        .expect("read pending")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.iter().all(|n| !n.ends_with(".tmp")), "temp file left: {names:?}");

    let back = store.load("cap-0001").expect("load");
    assert_eq!(back, rec);
    cleanup(&root);
}

#[test]
fn failed_write_leaves_no_record() {
    let root = scratch("failed_write_leaves_no_record");
    // A plain file named `pending` makes create_dir_all fail.
    fs::write(root.join("pending"), b"not a folder").expect("write blocker");
    let store = Store::new(&root);

    let res = store.persist(&sample("cap-0002"));
    assert!(res.is_err(), "persist should fail");
    assert!(!root.join("pending").join("cap-0002.json").exists());

    let entries: Vec<String> = fs::read_dir(&root)
        .expect("read root")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries, vec!["pending".to_string()]);
    cleanup(&root);
}

#[test]
fn rename_failure_leaves_no_temp() {
    let root = scratch("rename_failure_leaves_no_temp");
    let pending = root.join("pending");
    // A non-empty folder at the final record path makes the rename fail
    // after the temp file has already been written.
    fs::create_dir_all(pending.join("cap-0003.json")).expect("make blocker folder");
    fs::write(pending.join("cap-0003.json").join("keep"), b"x").expect("fill blocker");
    let store = Store::new(&root);

    let res = store.persist(&sample("cap-0003"));
    assert!(res.is_err(), "persist should fail when rename fails");

    let names: Vec<String> = fs::read_dir(&pending)
        .expect("read pending")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.iter().all(|n| !n.ends_with(".tmp")), "temp file left: {names:?}");
    assert!(!pending.join("cap-0003.json").is_file(), "half record present");
    cleanup(&root);
}

#[test]
fn id_with_path_is_refused() {
    let root = scratch("id_with_path_is_refused");
    let store = Store::new(&root);

    for id in ["../escape", "a/b", "a\\b", "", ".", "..", "a\0b"] {
        assert!(store.persist(&sample(id)).is_err(), "persist accepted {id:?}");
        assert!(store.load(id).is_err(), "load accepted {id:?}");
    }

    assert!(!root.join("escape.json").exists());
    assert!(!std::env::temp_dir().join("escape.json").exists());
    cleanup(&root);
}
