# sniff

**Sniff out your local Git repositories and jump straight into one.**

`sniff` is a small, fast launcher for the terminal, written in Rust. Type a few
letters, press <kbd>Enter</kbd>, and the repository opens in your editor with your
shell already inside its folder. A friendly bloodhound does the tracking.

**[Website and live demo](https://c-jean.github.io/sniff-launcher/)**

<p align="center">
  <img src="docs/images/hero.png" alt="sniff in full screen, listing repositories with their branch, folder and last activity" width="890">
</p>

## Features

- **Finds your repositories** in the folders you choose, worktrees included, and
  shows them as they are found.
- **Fuzzy search** as you type, by repository name or branch.
- **Recent work first**, based on your latest commit, checkout or pull, or the
  last time you opened it with `sniff`.
- **Opens in your editor** and moves your terminal to the repository.
- **Inline or full screen**, with keyboard and mouse support.
- **Color themes** for dark and light terminals.
- **Jump without the list:** `sniff api` goes straight there when only one
  repository fits.

## Installation

You need [Git](https://git-scm.com) and a recent stable
[Rust toolchain](https://rustup.rs).

```sh
cargo install --git https://github.com/c-jean/sniff-launcher
```

Or from a local clone:

```sh
git clone https://github.com/c-jean/sniff-launcher
cd sniff-launcher
cargo install --path .
```

### Shell integration

A program cannot change the directory of the shell that started it, so `sniff`
ships a small shell function that does it. Add the line for your shell to its
startup file, then open a new terminal.

| Shell      | Startup file | Line to add                                        |
| ---------- | ------------ | -------------------------------------------------- |
| PowerShell | `$PROFILE`   | `sniff init powershell \| Out-String \| Invoke-Expression` |
| Bash       | `~/.bashrc`  | `eval "$(sniff init bash)"`                        |
| Zsh        | `~/.zshrc`   | `eval "$(sniff init zsh)"`                         |

Without it, `sniff` still opens your editor, and <kbd>Tab</kbd> prints the path of
the repository instead of going there.

## Getting started

```sh
sniff
```

The first run asks where you keep your projects. Mark one or more folders, press
<kbd>Enter</kbd>, and the list appears. Run `sniff setup` to change them later.

<p align="center">
  <img src="docs/images/setup.png" alt="The folder chooser, with two folders marked" width="890">
</p>

## The list

By default the list appears right below your prompt and disappears when you are
done.

<p align="center">
  <img src="docs/images/inline.png" alt="The inline list below a PowerShell prompt" width="890">
</p>

Start typing to filter. Matching characters are highlighted.

<p align="center">
  <img src="docs/images/search.png" alt="Searching for api" width="890">
</p>

| Key | Action |
| --- | --- |
| <kbd>↑</kbd> <kbd>↓</kbd>, <kbd>Ctrl</kbd>+<kbd>P</kbd>/<kbd>N</kbd>, <kbd>Ctrl</kbd>+<kbd>K</kbd>/<kbd>J</kbd> | Move |
| <kbd>Page Up</kbd> <kbd>Page Down</kbd> <kbd>Home</kbd> <kbd>End</kbd> | Move faster |
| <kbd>Enter</kbd> | Open in the editor and go to the folder |
| <kbd>Tab</kbd> | Go to the folder only |
| <kbd>Esc</kbd> | Clear the search, then quit |
| <kbd>Ctrl</kbd>+<kbd>U</kbd> | Clear the search |
| <kbd>Ctrl</kbd>+<kbd>C</kbd> | Quit |

In full screen you can also scroll with the mouse wheel and click a repository to
open it.

In the folder chooser, <kbd>Space</kbd> or a click marks a folder, <kbd>→</kbd>
and <kbd>←</kbd> move in and out of folders, typing filters, <kbd>Enter</kbd>
saves and <kbd>Esc</kbd> cancels.

## Commands

| Command | What it does |
| --- | --- |
| `sniff` | Pick a repository from the list |
| `sniff <name>` | Open the matching repository, or list the matches |
| `sniff setup` | Choose the folders to search, interactively |
| `sniff add <folder>...` | Search one or more folders too |
| `sniff remove <folder>` | Stop searching in a folder |
| `sniff editor <command>` | Set the editor, for example `cursor` or `"code -n"` |
| `sniff layout inline\|fullscreen` | Choose how the list is shown |
| `sniff theme bloodhound\|midnight\|moss\|daylight` | Choose the colors |
| `sniff animation on\|off` | Turn the mascot's animation on or off |
| `sniff config` | Show the current configuration |
| `sniff init powershell\|bash\|zsh` | Print the shell function |

## Themes

`bloodhound` (default), `midnight` and `moss` are for dark terminals, and
`daylight` is for light ones. The background is always your terminal's own.

```sh
sniff theme midnight
```

<p align="center">
  <img src="docs/images/themes.png" alt="The Bloodhound, Midnight and Moss themes" width="890">
</p>

<p align="center">
  <img src="docs/images/daylight.png" alt="The Daylight theme on a light terminal" width="890">
</p>

## Configuration

Settings live in `config.toml`, in your system's configuration directory:

| System  | Location |
| ------- | -------- |
| Windows | `%APPDATA%\sniff\config.toml` |
| Linux   | `~/.config/sniff/config.toml` |
| macOS   | `~/Library/Application Support/sniff/config.toml` |

```toml
roots = ["C:\\dev\\work", "C:\\dev\\personal"]
editor = "code"
layout = "inline"        # or "fullscreen"
animation = true
theme = "bloodhound"     # or "midnight", "moss", "daylight"
```

Set the `SNIFF_CONFIG` environment variable to use a different file.

### How repositories are found

- A repository is any folder that contains `.git`.
- `node_modules` and `target` folders are skipped, and symbolic links are not
  followed.
- `sniff` does not look for repositories inside another one, unless that one is a
  folder you added yourself.

## Platform support

`sniff` is developed and tested on Windows. Linux and macOS are supported by the
code but have not been tested yet.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
```

The landing page lives in [`website/`](website), with its own instructions.

## License

Released under the [MIT License](LICENSE).
