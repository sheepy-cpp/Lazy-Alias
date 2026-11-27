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
            "--remove" => flags.remove = true,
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
