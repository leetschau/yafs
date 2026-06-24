use std::fs;

use file_sync::scan;
use tempfile::tempdir;

#[test]
fn scan_lists_files_with_hashes() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("a.txt"), "hello").unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    fs::write(dir.path().join("sub").join("b.txt"), "world!").unwrap();

    let manifest = scan::scan(dir.path(), None).unwrap();

    let paths: Vec<&str> = manifest.iter().map(|e| e.path.as_str()).collect();
    assert!(paths.contains(&"a.txt"));
    assert!(paths.contains(&"sub/b.txt"));

    let a = manifest.iter().find(|e| e.path == "a.txt").unwrap();
    assert_eq!(a.size, 5);
    assert!(!a.hash.is_empty());
    assert!(a.modified.is_some());
}

#[test]
fn scan_respects_depth_limit() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("top.txt"), "x").unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    fs::write(dir.path().join("sub").join("deep.txt"), "y").unwrap();

    let manifest = scan::scan(dir.path(), Some(1)).unwrap();
    let paths: Vec<&str> = manifest.iter().map(|e| e.path.as_str()).collect();
    assert!(paths.contains(&"top.txt"));
    assert!(!paths.contains(&"sub/deep.txt"));
}
