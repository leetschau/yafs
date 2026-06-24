use std::collections::HashSet;

use crate::model::{Diff, Manifest};

/// Entries in `src` whose content hash does not appear anywhere in `dst`.
///
/// Comparison is content-based: a file is considered already present in `dst`
/// if an entry with the same hash exists at *any* path, so identical files that
/// merely live under a different relative path are not re-emitted.
pub fn compare(src: &Manifest, dst: &Manifest) -> Diff {
    let dst_hashes: HashSet<&str> = dst.iter().map(|e| e.hash.as_str()).collect();
    src.iter()
        .filter(|e| !dst_hashes.contains(e.hash.as_str()))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Entry;

    fn entry(path: &str, hash: &str) -> Entry {
        Entry {
            path: path.to_string(),
            hash: hash.to_string(),
            size: 0,
            modified: None,
        }
    }

    #[test]
    fn finds_missing_and_changed() {
        let src = vec![entry("a", "1"), entry("b", "2"), entry("c", "3")];
        let dst = vec![entry("b", "2"), entry("c", "X")];
        let diff = compare(&src, &dst);
        let paths: Vec<&str> = diff.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, vec!["a", "c"]);
    }

    #[test]
    fn empty_dst_returns_all_src() {
        let src = vec![entry("a", "1"), entry("b", "2")];
        assert_eq!(compare(&src, &Vec::new()).len(), 2);
    }

    #[test]
    fn identical_manifests_yield_empty_diff() {
        let src = vec![entry("a", "1")];
        assert!(compare(&src, &src).is_empty());
    }

    #[test]
    fn same_hash_at_different_path_is_excluded() {
        let src = vec![entry("dir/a", "1"), entry("x", "2")];
        let dst = vec![entry("dir/b", "1")];
        let diff = compare(&src, &dst);
        let paths: Vec<&str> = diff.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, vec!["x"]);
    }
}
