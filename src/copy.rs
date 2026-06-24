use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::model::{Diff, Entry};
use crate::picker::Picker;

pub fn copy(diff: &Diff, from: &Path, dest: &Path, picker: Option<&dyn Picker>) -> Result<usize> {
    let selected: Vec<Entry> = match picker {
        Some(p) => p.pick(diff).context("selecting files interactively")?,
        None => diff.to_vec(),
    };

    let mut count = 0;
    for entry in &selected {
        let src = from.join(&entry.path);
        let dst = dest.join(&entry.path);
        if !src.exists() {
            anyhow::bail!("missing source file: {}", src.display());
        }
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("creating directory `{}`", parent.display()))?;
        }
        fs::copy(&src, &dst)
            .with_context(|| format!("copying `{}` -> `{}`", src.display(), dst.display()))?;
        count += 1;
    }

    Ok(count)
}
