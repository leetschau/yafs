use std::cmp::Ordering;

use anyhow::{anyhow, bail, Result};
use chrono::{DateTime, Utc};
use inquire::MultiSelect;

use crate::model::Entry;

/// A sortable field of an [`Entry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Size,
    Time,
    Name,
}

/// A single sort criterion: which [`Field`] to sort by and in which direction.
#[derive(Debug, Clone, Copy)]
pub struct SortKey {
    pub field: Field,
    pub desc: bool,
}

/// Parse a list of sort specifiers (e.g. `["size", "time", "-name"]`) into
/// [`SortKey`]s.  Prefix a name with `-` for descending order.
pub fn parse_sort_spec(spec: &[String]) -> Result<Vec<SortKey>> {
    spec.iter()
        .map(|s| {
            let (desc, name) = match s.strip_prefix('-') {
                Some(rest) => (true, rest),
                None => (false, s.as_str()),
            };
            let field = match name {
                "size" => Field::Size,
                "time" => Field::Time,
                "name" => Field::Name,
                other => bail!("unknown sort key `{other}` (valid: size, time, name)"),
            };
            Ok(SortKey { field, desc })
        })
        .collect()
}

/// Sort `entries` in place using `keys` as a composite comparator.  Later keys
/// act as tie-breakers for earlier ones.
pub fn sort_entries(entries: &mut [Entry], keys: &[SortKey]) {
    if keys.is_empty() {
        return;
    }
    entries.sort_by(|a, b| {
        for key in keys {
            let ord = match key.field {
                Field::Size => a.size.cmp(&b.size),
                Field::Time => a.modified.cmp(&b.modified),
                Field::Name => a.path.cmp(&b.path),
            };
            let ord = if key.desc { ord.reverse() } else { ord };
            if ord != Ordering::Equal {
                return ord;
            }
        }
        Ordering::Equal
    });
}

pub trait Picker {
    fn pick(&self, entries: &[Entry]) -> Result<Vec<Entry>>;
}

pub struct InquirePicker;

impl Picker for InquirePicker {
    fn pick(&self, entries: &[Entry]) -> Result<Vec<Entry>> {
        if entries.is_empty() {
            return Ok(Vec::new());
        }

        let choices: Vec<Choice> = entries
            .iter()
            .enumerate()
            .map(|(i, e)| Choice {
                index: i,
                label: format_entry(i, e),
            })
            .collect();

        let selected = MultiSelect::new(
            "Select files to copy (type to filter, <space> to toggle, <enter> to confirm):",
            choices,
        )
        .with_page_size(20)
        .prompt()
        .map_err(|e| anyhow!("interactive selection failed: {e}"))?;

        let mut result = Vec::with_capacity(selected.len());
        for choice in selected {
            if let Some(e) = entries.get(choice.index) {
                result.push(e.clone());
            }
        }
        Ok(result)
    }
}

struct Choice {
    index: usize,
    label: String,
}

impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

fn format_entry(index: usize, entry: &Entry) -> String {
    format!(
        "{:>4}  {:>10}  {:<16}  {}",
        index,
        human_size(entry.size),
        entry.modified.map_or_else(|| "-".to_string(), format_date),
        entry.path,
    )
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{:.1} {}", size, UNITS[unit])
}

fn format_date(secs: i64) -> String {
    DateTime::<Utc>::from_timestamp(secs, 0)
        .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "-".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_size_bytes() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(512), "512 B");
    }

    #[test]
    fn human_size_units() {
        assert_eq!(human_size(1024), "1.0 KiB");
        assert_eq!(human_size(1536), "1.5 KiB");
        assert_eq!(human_size(1024 * 1024), "1.0 MiB");
    }

    #[test]
    fn format_entry_contains_path_and_size() {
        let entry = Entry {
            path: "a/b.txt".into(),
            hash: "h".into(),
            size: 2048,
            modified: None,
        };
        let rendered = format_entry(3, &entry);
        assert!(rendered.contains("a/b.txt"));
        assert!(rendered.contains("KiB"));
    }

    fn make_entry(path: &str, size: u64, modified: Option<i64>) -> Entry {
        Entry {
            path: path.into(),
            hash: "h".into(),
            size,
            modified,
        }
    }

    #[test]
    fn parse_sort_spec_basic() {
        let keys = parse_sort_spec(&["size".into(), "time".into(), "name".into()]).unwrap();
        assert_eq!(keys.len(), 3);
        assert_eq!(keys[0].field, Field::Size);
        assert!(!keys[0].desc);
    }

    #[test]
    fn parse_sort_spec_descending() {
        let keys = parse_sort_spec(&["-size".into()]).unwrap();
        assert_eq!(keys[0].field, Field::Size);
        assert!(keys[0].desc);
    }

    #[test]
    fn parse_sort_spec_invalid() {
        assert!(parse_sort_spec(&["bad".into()]).is_err());
    }

    #[test]
    fn sort_by_size_then_name() {
        let mut entries = vec![
            make_entry("b", 100, None),
            make_entry("a", 200, None),
            make_entry("c", 100, None),
        ];
        let keys = parse_sort_spec(&["size".into(), "name".into()]).unwrap();
        sort_entries(&mut entries, &keys);
        let paths: Vec<&str> = entries.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, vec!["b", "c", "a"]);
    }

    #[test]
    fn sort_descending_size() {
        let mut entries = vec![make_entry("a", 100, None), make_entry("b", 200, None)];
        let keys = parse_sort_spec(&["-size".into()]).unwrap();
        sort_entries(&mut entries, &keys);
        assert_eq!(entries[0].size, 200);
        assert_eq!(entries[1].size, 100);
    }

    #[test]
    fn sort_by_time_desc_with_ties() {
        let mut entries = vec![
            make_entry("a", 10, Some(100)),
            make_entry("c", 10, Some(300)),
            make_entry("b", 10, Some(300)),
        ];
        let keys = parse_sort_spec(&["-time".into(), "name".into()]).unwrap();
        sort_entries(&mut entries, &keys);
        let paths: Vec<&str> = entries.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, vec!["b", "c", "a"]);
    }

    #[test]
    fn sort_empty_keys_is_noop() {
        let mut entries = vec![make_entry("b", 1, None), make_entry("a", 2, None)];
        let original: Vec<String> = entries.iter().map(|e| e.path.clone()).collect();
        sort_entries(&mut entries, &[]);
        let after: Vec<String> = entries.iter().map(|e| e.path.clone()).collect();
        assert_eq!(original, after);
    }
}
