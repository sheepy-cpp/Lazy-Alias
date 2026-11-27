// Copyright (c) 2026 Sheepy (sheepy-cpp)
//
// SPDX-License-Identifier: BSD-2-Clause

const RESERVED_NAMES: [&str; 6] = ["lazyalias", "alias", "unalias", "test", "source", "."];

#[derive(Debug, Clone, PartialEq)]
pub struct Alias {
    pub name: String,
    pub command: String,
}

impl Alias {
    pub fn new(name: &str, command: &str) -> Result<Alias, String> {
        let name = name.trim();
        let command = command.trim();

        validate_name(name)?;

        if command.is_empty() {
            return Err("the command must not be empty".to_string());
        }
        if command.contains(['\n', '\r']) {
            return Err("the command must not contain line breaks".to_string());
        }

        Ok(Alias {
            name: name.to_string(),
            command: command.to_string(),
        })
    }

    pub fn to_line(&self) -> String {
        format!(
            "alias {}='{}'",
            self.name,
            self.command.replace('\'', "'\\''")
        )
    }

    fn unquote(raw: &str) -> Option<String> {
        let raw = raw.trim();

        if raw.starts_with('\'') || raw.ends_with('\'') {
            if raw.len() < 2 || !raw.starts_with('\'') || !raw.ends_with('\'') {
                return None;
            }
            return Some(raw[1..raw.len() - 1].replace("'\\''", "'"));
        }

        if raw.starts_with('"') || raw.ends_with('"') {
            if raw.len() < 2 || !raw.starts_with('"') || !raw.ends_with('"') {
                return None;
            }
            return Some(raw[1..raw.len() - 1].to_string());
        }

        Some(raw.to_string())
    }

    pub fn from_line(line: &str) -> Option<Alias> {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            return None;
        }

        let without_prefix = trimmed.strip_prefix("alias ")?;
        let (raw_name, raw_command) = without_prefix.split_once('=')?;
        let command = Self::unquote(raw_command)?;

        Alias::new(raw_name, &command).ok()
    }
}

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("the alias name must not be empty".to_string());
    }
    if name.starts_with('-') {
        return Err("the alias name must not start with a hyphen".to_string());
    }
    if let Some(c) = name
        .chars()
        .find(|c| !(c.is_alphanumeric() || "_-.+:".contains(*c)))
    {
        return Err(format!(
            "the alias name '{}' contains the invalid character '{}'",
            name, c
        ));
    }
    if RESERVED_NAMES.contains(&name) {
        return Err(format!(
            "'{}' is reserved, an alias with this name could break your shell",
            name
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_with_quotes() {
        let alias = Alias::new("say", r#"echo "it's fine""#).unwrap();
        assert_eq!(Alias::from_line(&alias.to_line()), Some(alias));
    }

    #[test]
    fn parses_double_quoted_lines() {
        assert_eq!(
            Alias::from_line(r#"alias ll="ls -l""#),
            Some(Alias {
                name: "ll".into(),
                command: "ls -l".into()
            })
        );
    }

    #[test]
    fn ignores_comments_and_other_lines() {
        assert_eq!(Alias::from_line("# alias x='y'"), None);
        assert_eq!(Alias::from_line("export A=1"), None);
        assert_eq!(Alias::from_line(""), None);
    }

    #[test]
    fn rejects_bad_names() {
        for name in ["", " ", "a b", "a=b", "test", "lazyalias", "-x", ".", "a/b"] {
            assert!(Alias::new(name, "echo").is_err(), "name: {:?}", name);
        }
    }

    #[test]
    fn accepts_valid_names() {
        for name in ["ll", "my-alias", "git.st", "foo_bar", "a+b", "a:b"] {
            assert!(Alias::new(name, "echo").is_ok(), "name: {:?}", name);
        }
    }

    #[test]
    fn rejects_bad_commands() {
        assert!(Alias::new("x", "").is_err());
        assert!(Alias::new("x", "   ").is_err());
        assert!(Alias::new("x", "a\nb").is_err());
        assert!(Alias::new("x", "a\rb").is_err());
    }

    #[test]
    fn rejects_invalid_lines() {
        assert_eq!(Alias::from_line("alias = 'echo'"), None);
        assert_eq!(Alias::from_line("alias test='echo'"), None);
        assert_eq!(Alias::from_line("alias x='"), None);
        assert_eq!(Alias::from_line("alias x=''"), None);
    }
}
