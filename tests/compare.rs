use file_sync::compare;
use file_sync::model::Entry;

fn entry(path: &str, hash: &str) -> Entry {
    Entry {
        path: path.to_string(),
        hash: hash.to_string(),
        size: 0,
        modified: None,
    }
}

#[test]
fn compare_returns_missing_entries() {
    let src = vec![entry("a", "1"), entry("b", "2")];
    let dst = vec![entry("b", "2")];
    let diff = compare::compare(&src, &dst);
    assert_eq!(diff.len(), 1);
    assert_eq!(diff[0].path, "a");
}
