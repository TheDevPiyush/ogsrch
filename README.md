# ogsrch

One simple command in place of `find`, `grep`, `cat`, `touch` and `rm`.

The terminal has a different command for every little file task, each with its own flags to remember. ogsrch brings them together in one easy tool, so you can get things done without looking up the syntax every time.

## Install

**Linux and macOS:**

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/thedevpiyush/ogsrch/releases/latest/download/ogsrch-installer.sh | sh
```

**Windows (PowerShell):**

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/thedevpiyush/ogsrch/releases/latest/download/ogsrch-installer.ps1 | iex"
```

**With Cargo:**

```bash
cargo install ogsrch
```

**From source** (needs [Rust](https://rustup.rs) 1.85 or newer):

```bash
git clone https://github.com/thedevpiyush/ogsrch.git
cd ogsrch
cargo install --path .
```

Then run `ogsrch --help` to get started.

## The problem

Say you want to find every `.env.local` file in your home folder, without digging through `node_modules`:

```bash
find ~ -iname "*.env.local*" -not -path "*/node_modules/*"
```

It works, but who remembers that? With ogsrch:

```bash
$ ogsrch -s ~ .env.local
/home/you/projects/blog/frontend/.env.local
/home/you/projects/shop/web/.env.local
/home/you/projects/portfolio/.env.local
```

- **Too many commands to remember.** One tool, with short and consistent flags.
- **Noisy results.** Hidden folders and ones like `node_modules` and `target` are skipped by default.
- **Slow searches.** Skipping those folders also makes searching much faster.

## Usage

```bash
# Search files and folders by name
ogsrch -s . readme

# Search for text inside files
ogsrch -g . "hello world"

# Include hidden and ignored folders
ogsrch -s . config --all

# Read a file
ogsrch -r notes.md

# Create a file (fails if it already exists)
ogsrch -c notes.md "hello world"

# Delete a file (permanent, doesn't go to the trash)
ogsrch -d notes.md
```

Text search skips binary files and anything over 5 MB.

It works with other tools too:

```bash
ogsrch -s . readme | wc -l
```

## Status

ogsrch is a work in progress, and more commands are on the way.

The codebase is hand-written by me, not vibe-coded. I use AI only as a learning aid, for explanations, reviews and example snippets.

## License

[MIT](LICENSE)