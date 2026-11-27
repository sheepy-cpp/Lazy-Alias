// Copyright (c) 2026 Sheepy (sheepy-cpp)
//
// SPDX-License-Identifier: BSD-2-Clause

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use crate::config;

const BEGIN_MARKER: &str = "# >>> lazyalias managed block >>>";
const END_MARKER: &str = "# <<< lazyalias managed block <<<";

const SOURCE_LINE: &str =
    r#"[ -f "$HOME/.config/lazyalias/aliases" ] && source "$HOME/.config/lazyalias/aliases""#;
const LEGACY_SOURCE_LINE: &str = r#"source "$HOME/.config/lazyalias/aliases""#;

const LEGACY_BLOCK: &str = r#"# lazyalias
[ -f "$HOME/.config/lazyalias/aliases" ] && source "$HOME/.config/lazyalias/aliases"
lazyalias() {
    command lazyalias "$@"
    local rc=$?
    [ -f "$HOME/.config/lazyalias/aliases" ] && source "$HOME/.config/lazyalias/aliases"
    return $rc
}"#;

fn shell_block() -> String {
    format!(
        r#"{BEGIN_MARKER}
{SOURCE_LINE}
lazyalias() {{
    command lazyalias "$@"
    local rc=$?
    {SOURCE_LINE}
    return $rc
}}
{END_MARKER}"#
    )
}

fn trim_trailing_blanks(lines: &mut Vec<String>) {
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
}

fn update_content(content: &str) -> io::Result<String> {
    let content = content.replace(LEGACY_BLOCK, "");
    let mut kept = Vec::new();
    let mut inside_block = false;

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed == BEGIN_MARKER {
            if inside_block {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "nested lazyalias blocks",
                ));
            }
            inside_block = true;
            continue;
        }

        if trimmed == END_MARKER {
            if !inside_block {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "unexpected lazyalias end marker",
                ));
            }
            inside_block = false;
            continue;
        }

        if inside_block {
            continue;
        }

        if trimmed == "# lazyalias" || trimmed == SOURCE_LINE || trimmed == LEGACY_SOURCE_LINE {
            continue;
        }

        kept.push(line.to_string());
    }

    if inside_block {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "incomplete lazyalias block",
        ));
    }

    trim_trailing_blanks(&mut kept);
    let mut result = kept.join("\n");

    if !result.is_empty() {
        result.push_str("\n\n");
    }
    result.push_str(&shell_block());
    result.push('\n');
    Ok(result)
}

fn atomic_write(path: &Path, content: &str) -> io::Result<()> {
    let tmp = path.with_file_name(".bashrc.lazyalias.tmp");
    let result = (|| -> io::Result<()> {
        fs::write(&tmp, content)?;
        fs::rename(&tmp, path)?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

pub fn setup(debug: bool) -> io::Result<()> {
    let mut path = config::home_dir()?;
    path.push(".bashrc");

    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };

    let new_content = update_content(&content)?;

    if new_content == content {
        if debug {
            println!("lazyalias: ~/.bashrc is already up to date");
        }
        return Ok(());
    }

    if path.exists() {
        let backup = path.with_file_name(".bashrc.bak");
        if !backup.exists() {
            fs::copy(&path, &backup)?;
        }
    }

    atomic_write(&path, &new_content)?;
    println!("lazyalias: updated ~/.bashrc; run 'source ~/.bashrc' or open a new terminal");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_shell_block() {
        let result = update_content("export TEST=1\n").unwrap();
        assert!(result.contains("export TEST=1"));
        assert!(result.contains(BEGIN_MARKER));
        assert!(result.contains(END_MARKER));
    }

    #[test]
    fn does_not_duplicate_shell_block() {
        let first = update_content("").unwrap();
        assert_eq!(first, update_content(&first).unwrap());
    }

    #[test]
    fn preserves_existing_content() {
        let result = update_content("export TEST=1\nalias ll='ls -l'\n").unwrap();
        assert!(result.contains("export TEST=1"));
        assert!(result.contains("alias ll='ls -l'"));
    }

    #[test]
    fn replaces_existing_managed_block() {
        let original = format!(
            "export TEST=1\n\n{}\nold content\n{}\n",
            BEGIN_MARKER, END_MARKER
        );
        let result = update_content(&original).unwrap();
        assert!(result.contains("export TEST=1"));
        assert!(!result.contains("old content"));
        assert_eq!(result.matches(BEGIN_MARKER).count(), 1);
    }

    #[test]
    fn rejects_incomplete_managed_block() {
        let original = format!("export TEST=1\n{}\n", BEGIN_MARKER);
        assert!(update_content(&original).is_err());
    }

    #[test]
    fn migrates_legacy_block() {
        let result = update_content(LEGACY_BLOCK).unwrap();
        assert!(!result.contains("# lazyalias\n"));
        assert!(result.contains(BEGIN_MARKER));
        assert!(result.contains(END_MARKER));
    }
}
