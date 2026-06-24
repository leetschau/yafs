use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub hash: String,
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<i64>,
}

pub type Manifest = Vec<Entry>;
pub type Diff = Vec<Entry>;

pub fn load_manifest(path: &Path) -> Result<Manifest> {
    let data = std::fs::read_to_string(path)
        .with_context(|| format!("reading manifest `{}`", path.display()))?;
    serde_json::from_str(&data).with_context(|| format!("parsing manifest `{}`", path.display()))
}

pub fn write_manifest(entries: &[Entry], path: &Path) -> Result<()> {
    let json = serde_json::to_string_pretty(entries).context("serializing manifest")?;
    std::fs::write(path, json).with_context(|| format!("writing manifest `{}`", path.display()))
}
