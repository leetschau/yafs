use std::fs;

use file_sync::copy;
use file_sync::model::Entry;
use tempfile::tempdir;

#[test]
fn copy_preserves_folder_structure() {
    let src = tempdir().unwrap();
    let dst = tempdir().unwrap();
    fs::create_dir(src.path().join("sub")).unwrap();
    fs::write(src.path().join("sub").join("f.txt"), "data").unwrap();

    let diff = vec![Entry {
        path: "sub/f.txt".into(),
        hash: "h".into(),
        size: 4,
        modified: None,
    }];

    let count = copy::copy(&diff, src.path(), dst.path(), None).unwrap();
    assert_eq!(count, 1);

    let content = fs::read_to_string(dst.path().join("sub").join("f.txt")).unwrap();
    assert_eq!(content, "data");
}

#[test]
fn copy_bails_on_missing_source() {
    let src = tempdir().unwrap();
    let dst = tempdir().unwrap();
    let diff = vec![Entry {
        path: "nope.txt".into(),
        hash: "h".into(),
        size: 0,
        modified: None,
    }];
    assert!(copy::copy(&diff, src.path(), dst.path(), None).is_err());
}
