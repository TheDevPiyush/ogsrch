# ogsrch

ogsrch is a simple, fast command-line tool for working with files, written in Rust.

The terminal has a different command for every little file task, each with its own flags to remember. ogsrch brings them together in one easy tool, so you can get things done without looking up the syntax every time.

## The problem

Say you want to find all **.env.local** files in your pc, without digging through `node_modules`:

```bash
$ find . -iname "*.env.local*" -not -path "*/node_modules/*"
```

It works, but who remembers that? With ogsrch:

```bash
$ ogsrch -s ~ ".env.local"
/home/piyush/code_projects/org/edufnd.com/codefrnd/frontend/.env.local
/home/piyush/code_projects/personal/important/multiplayer-ludo-game/web/.env.local
/home/piyush/code_projects/personal/important/thedevpiyush.com---v2/.env.local
```

- **Too many commands to remember.** One tool, with short and consistent flags.
- **Noisy results.** Hidden folders and ones like `node_modules` and `target` are skipped by default.
- **Slow searches.** Skipping those folders also makes searching much faster.

## Install

You'll need [Rust](https://rustup.rs) 1.77 or newer.

```bash
git clone git@github.com:TheDevPiyush/ogsrch.git
cd ogsrch
cargo install --path .
```

## Usage

```bash
# Search the current folder
ogsrch -s . readme

# Search your home folder
ogsrch -s ~ .env.example

# Include hidden and ignored folders
ogsrch -s . config --all

# Read a file
ogsrch -r notes.md

# Create a file (fails if it already exists)
ogsrch -c notes.md "hello world"

# Delete a file (permanent, doesn't go to the trash)
ogsrch -d notes.md
```

It works with other tools too:

```bash
ogsrch -s . readme | wc -l
```

## Status

ogsrch is a work in progress, and more commands are on the way.

codebase for ogsrch is hand-written by me, not vibe-coded. I use AI only as a learning aid, for explanations, reviews and example snippets.