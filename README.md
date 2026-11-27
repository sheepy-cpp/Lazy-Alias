# Lazy Alias

Hello there,

this is my first Rust project!

LazyAlias is a small and fast CLI tool to create and manage shell aliases without having to manually edit your shell configuration files.

## Installation

### ONLY WORKS FOR BASH AT THE MOMENT

There are currently two ways to install LazyAlias

### Cargo

If you have Rust and Cargo installed, simply run:

```bash
cargo install --git https://github.com/Sheepy-cpp/Lazy-Alias.git --tag v1.0.0
```

### Precompiled binary

You can also download the precompiled Linux binary from the [releases](https://github.com/Sheepy-cpp/Lazy-Alias/releases).

Then make it executable and install it globally:

```
chmod +x lazyalias-1-0-0-linux-x86_64
sudo install -Dm755 lazyalias-1-0-0-linux-x86_64 /usr/local/bin/lazyalias
```

## Usage

Create an alias:

```
lazyalias <name> "<command>"
```

Example:

```
lazyalias docs "cd ~/Documents/"
```

List all aliases:

```
lazyalias --list
```

For more information:

```
lazyalias --help
```

## License

This project is licensed under the BSD 2-Clause License.

## Plans & Updates

There are probably still things that could be improved, and bugs might show up along the way.
I'll keep working on this project and see where it goes.
updates will follow to this file and repo ^^

I hope this tool will be of use for you :)

-Sheepy

