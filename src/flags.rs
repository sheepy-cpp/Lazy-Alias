// Copyright (c) 2026 Sheepy (sheepy-cpp)
//
// SPDX-License-Identifier: BSD-2-Clause

use std::env;

#[derive(Debug, Default)]
pub struct Flags {
    pub debug: bool,
    pub list: bool,
    pub number: bool,
    pub help: bool,
    pub version: bool,
    pub remove: bool,
    pub args: Vec<String>,
}

pub fn check_flags() -> Result<Flags, String> {
    let mut flags = Flags::default();
    let mut args = env::args().skip(1).peekable();

    while let Some(arg) = args.next_if(|arg| arg.starts_with('-') && arg.len() > 1) {
        match arg.as_str() {
            "--" => break,
            "--debug" => flags.debug = true,
            "--version" => flags.version = true,
            "-r" | "--remove" => flags.remove = true,
            "-l" | "--list" => flags.list = true,
            "-n" | "--numb" => flags.number = true,
            "-h" | "--help" => flags.help = true,
            "-ln" | "-nl" => {
                flags.list = true;
                flags.number = true;
            }
            other => {
                return Err(format!(
                    "unknown or invalid flag '{}' (see lazyalias --help)",
                    other
                ));
            }
        }
    }

    flags.args = args.collect();
    Ok(flags)
}

fn parse_range(arg: &str) -> Result<Vec<usize>, String> {
    if let Some((start, end)) = arg.split_once('-') {
        let start: usize = start
            .parse()
            .map_err(|_| format!("invalid number: '{start}' in '{arg}'"))?;
        let end: usize = end
            .parse()
            .map_err(|_| format!("invalid number: '{end}' in '{arg}'"))?;
        if start > end {
            return Err(format!("range start is greater than the end: '{arg}'"));
        }
        if end - start > 10_000 {
            return Err(format!("the selected range is too large: '{arg}'"));
        }
        Ok((start..=end).collect())
    } else {
        let n: usize = arg
            .parse()
            .map_err(|_| format!("invalid number: '{arg}'"))?;
        Ok(vec![n])
    }
}

impl Flags {
    pub fn indices(&self) -> Result<Vec<usize>, String> {
        let mut out = Vec::new();
        for arg in &self.args {
            out.extend(parse_range(arg)?);
        }
        out.sort_unstable();
        out.dedup();
        Ok(out)
    }
}
