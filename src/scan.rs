use std::fs;
use std::io;
use std::path::Path;
use std::time::UNIX_EPOCH;

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

use crate::model::{Entry, Manifest};

pub fn scan(folder: &Path, depth: Option<usize>) -> Result<Manifest> {
    let mut walker = WalkDir::new(folder);
    if let Some(max_depth) = depth {
        walker = walker.max_depth(max_depth);
    }

    let mut manifest = Manifest::new();
    for entry in walker.into_iter() {
        let entry = entry.context("walking directory tree")?;
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let hash = hash_file(path).with_context(|| format!("hashing `{}`", path.display()))?;
        let metadata = entry.metadata().ok();
        let size = metadata.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified = metadata
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64);
        let rel = path
            .strip_prefix(folder)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();
        manifest.push(Entry {
            path: rel,
            hash,
            size,
            modified,
        });
    }

    manifest.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(manifest)
}

fn hash_file(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path).with_context(|| format!("opening `{}`", path.display()))?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher).with_context(|| format!("reading `{}`", path.display()))?;
    Ok(format!("{:x}", hasher.finalize()))
}
