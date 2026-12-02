// Copyright (c) 2026 Sheepy (sheepy-cpp)
//
// SPDX-License-Identifier: BSD-2-Clause

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use crate::alias::Alias;
use std::collections::HashSet;

pub fn load_aliases(path: &Path) -> io::Result<Vec<Alias>> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(content.lines().filter_map(Alias::from_line).collect()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

fn write_aliases(path: &Path, aliases: &[Alias]) -> io::Result<()> {
    let mut content = String::new();
    for alias in aliases {
        content.push_str(&alias.to_line());
        content.push('\n');
    }

    let tmp = path.with_extension("tmp");
    let result = (|| -> io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        fs::rename(&tmp, path)?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

pub fn save_alias(path: &Path, new_alias: &Alias) -> io::Result<bool> {
    let mut aliases = load_aliases(path)?;
    let updated = if let Some(index) = aliases.iter().position(|a| a.name == new_alias.name) {
        aliases[index].command = new_alias.command.clone();
        true
    } else {
        aliases.push(new_alias.clone());
        false
    };
    write_aliases(path, &aliases)?;
    Ok(updated)
}

pub fn remove_aliases(path: &Path, numbers: &[usize]) -> io::Result<Vec<Alias>> {
    let to_remove: HashSet<usize> = numbers.iter().copied().collect();
    let aliases = load_aliases(path)?;
    let mut kept = Vec::new();
    let mut removed = Vec::new();

    for (index, alias) in aliases.into_iter().enumerate() {
        if to_remove.contains(&(index + 1)) {
            removed.push(alias);
        } else {
            kept.push(alias);
        }
    }

    if !removed.is_empty() {
        write_aliases(path, &kept)?;
    }
    
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn test_path() -> std::path::PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "lazyalias-test-{}-{}.aliases",
            std::process::id(),
            id
        ))
    }

    #[test]
    fn missing_file_returns_empty_list() {
        let path = test_path();
        assert!(load_aliases(&path).unwrap().is_empty());
    }

    #[test]
    fn saves_and_loads_aliases() {
        let path = test_path();
        let alias = Alias::new("ll", "ls -l").unwrap();
        assert!(!save_alias(&path, &alias).unwrap());
        assert_eq!(load_aliases(&path).unwrap(), vec![alias]);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn updates_existing_alias() {
        let path = test_path();
        let first = Alias::new("ll", "ls").unwrap();
        let second = Alias::new("ll", "ls -lah").unwrap();
        save_alias(&path, &first).unwrap();
        assert!(save_alias(&path, &second).unwrap());
        assert_eq!(load_aliases(&path).unwrap(), vec![second]);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn saves_multiple_aliases() {
        let path = test_path();
        let first = Alias::new("ll", "ls -l").unwrap();
        let second = Alias::new("gs", "git status").unwrap();
        save_alias(&path, &first).unwrap();
        save_alias(&path, &second).unwrap();
        assert_eq!(load_aliases(&path).unwrap(), vec![first, second]);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn removes_selected_aliases() {
        let path = test_path();
        let first = Alias::new("ll", "ls -l").unwrap();
        let second = Alias::new("gs", "git status").unwrap();
        let third = Alias::new("gp", "git push").unwrap();
        save_alias(&path, &first).unwrap();
        save_alias(&path, &second).unwrap();
        save_alias(&path, &third).unwrap();
        let removed = remove_aliases(&path, &[1, 3]).unwrap();
        assert_eq!(removed, vec![first, third]);
        assert_eq!(load_aliases(&path).unwrap(), vec![second]);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn removing_nonexistent_number_changes_nothing() {
        let path = test_path();
        let alias = Alias::new("ll", "ls -l").unwrap();
        save_alias(&path, &alias).unwrap();
        assert!(remove_aliases(&path, &[99]).unwrap().is_empty());
        assert_eq!(load_aliases(&path).unwrap(), vec![alias]);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn duplicate_remove_numbers_are_safe() {
        let path = test_path();
        let first = Alias::new("ll", "ls -l").unwrap();
        let second = Alias::new("gs", "git status").unwrap();
        save_alias(&path, &first).unwrap();
        save_alias(&path, &second).unwrap();
        assert_eq!(remove_aliases(&path, &[1, 1]).unwrap(), vec![first]);
        assert_eq!(load_aliases(&path).unwrap(), vec![second]);
        fs::remove_file(path).unwrap();
    }
}
