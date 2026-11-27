// Copyright (c) 2026 Sheepy (sheepy-cpp)
//
// SPDX-License-Identifier: BSD-2-Clause

mod alias;
mod config;
mod flags;
mod read_write;
mod shell;

use std::path::Path;
use std::process::ExitCode;

use alias::Alias;
use flags::Flags;

const HELP: &str = concat!(
    "Syntax: lazyalias [FLAGS]... <ALIAS NAME> <COMMAND>...\n\n",
    "Flags must come before the alias name. Several words after the name are joined\n",
    "into one command; quote the command if it contains special characters like & or |.\n\n",
    "If an alias with the name already exists, its command is replaced.\n\n",
    "Flags:\n",
    "   -l, --list                      Lists all aliases.\n",
    "   -n, --numb                      Numbers aliases when used with -l.\n",
    "   -ln, -nl                        Lists aliases with numbers.\n",
    "   -h, --help                      Prints this help text.\n",
    "   --version                       Prints version number.\n",
    "   --debug                         Prints debug information.\n",
    "   --remove <number>...            Removes aliases by their list number.\n\n",
    "Examples:\n",
    "   lazyalias -l                    Lists all aliases.\n",
    "   lazyalias -ln                   Lists all aliases with numbers.\n",
    "   lazyalias docs 'cd ~/Documents' Creates an alias.\n",
    "   lazyalias --remove 1 3          Removes aliases number 1 and 3.\n"
);

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("lazyalias: {}", message);
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let flags = flags::check_flags()?;

    if flags.help {
        if flags.version || flags.list || flags.remove || flags.debug || !flags.args.is_empty() {
            return Err("--help cannot be combined with other options".to_string());
        }
        print!("{}", HELP);
        return Ok(());
    }

    if flags.version {
        if flags.list || flags.remove || flags.debug || !flags.args.is_empty() {
            return Err("--version cannot be combined with other actions".to_string());
        }
        println!("lazyalias {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if flags.list && flags.remove {
        return Err("--list and --remove cannot be used together".to_string());
    }

    let path = config::alias_file()
        .map_err(|error| format!("could not prepare the config directory: {}", error))?;

    if let Err(error) = shell::setup(flags.debug) {
        eprintln!("lazyalias: warning: could not configure .bashrc: {}", error);
    }

    if flags.remove {
        return remove(&flags, &path);
    }
    if flags.list {
        return list(&flags, &path);
    }
    add(&flags, &path)
}

fn load(path: &Path) -> Result<Vec<Alias>, String> {
    read_write::load_aliases(path)
        .map_err(|error| format!("could not read {}: {}", path.display(), error))
}

fn remove(flags: &Flags, path: &Path) -> Result<(), String> {
    if flags.args.is_empty() {
        return Err("usage: lazyalias --remove <number>...".to_string());
    }

    let numbers = flags
        .args
        .iter()
        .map(|arg| {
            arg.parse::<usize>()
                .map_err(|_| format!("'{}' is not a valid alias number", arg))
        })
        .collect::<Result<Vec<_>, _>>()?;

    if numbers.contains(&0) {
        return Err("alias numbers start at 1".to_string());
    }

    let removed = read_write::remove_aliases(path, &numbers)
        .map_err(|error| format!("could not remove aliases: {}", error))?;

    if removed.is_empty() {
        println!("No aliases found at the given number(s).");
        return Ok(());
    }

    for alias in &removed {
        println!("Removed alias '{}'", alias.name);
    }

    println!(
        "Note: removed aliases stay active in open shells until you run \
         'unalias <name>' or open a new terminal."
    );
    Ok(())
}

fn list(flags: &Flags, path: &Path) -> Result<(), String> {
    if !flags.args.is_empty() {
        return Err("unexpected arguments after --list".to_string());
    }

    let aliases = load(path)?;
    if aliases.is_empty() {
        println!("No aliases found.");
        return Ok(());
    }

    println!("All aliases:");
    for (index, alias) in aliases.iter().enumerate() {
        if flags.number {
            println!("{} {}='{}'", index + 1, alias.name, alias.command);
        } else {
            println!("{}='{}'", alias.name, alias.command);
        }
    }
    Ok(())
}

fn add(flags: &Flags, path: &Path) -> Result<(), String> {
    if flags.number {
        return Err("-n can only be used together with -l or --list".to_string());
    }

    let (name, rest) = match flags.args.split_first() {
        Some((name, rest)) if !rest.is_empty() => (name, rest),
        _ => return Err("needs an alias name and a command (see lazyalias --help)".to_string()),
    };

    let alias = Alias::new(name, &rest.join(" "))?;

    if flags.debug {
        println!("DEBUG: Arguments = {:?}", flags.args);
        println!("DEBUG: Alias = {:?}", alias);
    }

    let updated = read_write::save_alias(path, &alias)
        .map_err(|error| format!("could not save the alias: {}", error))?;

    println!(
        "{} alias '{}'",
        if updated { "Updated" } else { "Added" },
        alias.name
    );

    if flags.debug {
        println!("DEBUG: Loaded aliases:");
        for alias in load(path)? {
            println!("{:?}", alias);
        }
    }
    Ok(())
}
