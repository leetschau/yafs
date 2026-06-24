use std::path::{Path, PathBuf};

use anyhow::{bail, Result};
use clap::{Parser, Subcommand};

use crate::compare;
use crate::copy;
use crate::model::{self, Entry};
use crate::picker::{parse_sort_spec, sort_entries, InquirePicker, Picker};
use crate::scan;

#[derive(Parser)]
#[command(
    name = "file-sync",
    version,
    about = "Inventory, compare, and copy file trees"
)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Recursively walk a folder, hash every file, emit a JSON manifest
    Scan {
        /// Folder to scan
        folder: PathBuf,
        /// Maximum recursion depth
        #[arg(long)]
        depth: Option<usize>,
        /// Output file (defaults to stdout)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Find entries in <src> manifest missing from <dst> manifest
    Compare {
        /// Source manifest JSON
        src: PathBuf,
        /// Destination manifest JSON
        dst: PathBuf,
        /// Output file (defaults to stdout)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Copy files listed in a diff into a destination path
    Copy {
        /// Diff JSON produced by compare
        diff: PathBuf,
        /// Destination directory
        dest: PathBuf,
        /// Source base directory to read files from
        #[arg(long, default_value = ".")]
        from: PathBuf,
        /// Interactively pick which files to copy
        #[arg(long)]
        pick: bool,
        /// Sort order for --pick (comma-separated: size, time, name; prefix `-` for descending)
        ///
        /// Only valid with --pick. When using a `-` prefix, pass the value
        /// with `=` to avoid ambiguity, e.g. `--sort-by=-size,name`.
        #[arg(long, value_delimiter = ',')]
        sort_by: Option<Vec<String>>,
    },
}

pub fn run() -> Result<()> {
    match Cli::parse().command {
        Command::Scan { folder, depth, out } => {
            let manifest = scan::scan(&folder, depth)?;
            write_output(&manifest, out.as_deref())?;
        }
        Command::Compare { src, dst, out } => {
            let src_manifest = model::load_manifest(&src)?;
            let dst_manifest = model::load_manifest(&dst)?;
            let diff = compare::compare(&src_manifest, &dst_manifest);
            write_output(&diff, out.as_deref())?;
        }
        Command::Copy {
            diff,
            dest,
            from,
            pick,
            sort_by,
        } => {
            if sort_by.is_some() && !pick {
                bail!("--sort-by can only be used with --pick");
            }
            let mut entries = model::load_manifest(&diff)?;
            if pick {
                let default_spec = vec!["size".to_string(), "time".to_string(), "name".to_string()];
                let spec = sort_by.as_ref().unwrap_or(&default_spec);
                let keys = parse_sort_spec(spec)?;
                sort_entries(&mut entries, &keys);
            }
            let picker: &dyn Picker = &InquirePicker;
            let count = copy::copy(&entries, &from, &dest, pick.then_some(picker))?;
            println!("copied {count} file(s)");
        }
    }
    Ok(())
}

fn write_output(entries: &[Entry], out: Option<&Path>) -> Result<()> {
    match out {
        Some(path) => model::write_manifest(entries, path)?,
        None => {
            let json = serde_json::to_string_pretty(entries)?;
            println!("{json}");
        }
    }
    Ok(())
}
