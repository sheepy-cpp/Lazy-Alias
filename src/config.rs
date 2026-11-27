// Copyright (c) 2026 Sheepy (sheepy-cpp)
//
// SPDX-License-Identifier: BSD-2-Clause

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

pub fn home_dir() -> io::Result<PathBuf> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))
}

pub fn alias_file() -> io::Result<PathBuf> {
    let mut path = home_dir()?;
    path.push(".config");
    path.push("lazyalias");
    fs::create_dir_all(&path)?;
    path.push("aliases");
    Ok(path)
}
